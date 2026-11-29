// jq builtin: a thin wrapper over the embedded gojq interpreter
// that lets scripts project, filter, and reshape values through
// jq expressions. The shell deliberately does not grow its own
// data-shaping operators; everything structured goes through jq.
package builtins

import (
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"math"
	"math/big"
	"slices"
	"strconv"
	"strings"

	"github.com/itchyny/gojq"

	"github.com/bpfman/bpfman/cmd/bpfman-shell/driver"
	"github.com/bpfman/bpfman/cmd/bpfman-shell/shell/runtime"
	"github.com/bpfman/bpfman/cmd/bpfman-shell/shell/semantics"
	"github.com/bpfman/bpfman/cmd/bpfman-shell/shell/syntax"
)

var jqHaltDefinitions []*gojq.FuncDef

func init() {
	// The first definition calls gojq's native halt_error, which bypasses jq try.
	query, err := gojq.Parse(`
		def halt($status):
			if ($status | type) == "number"
				and $status >= -2147483648 and $status <= 2147483647
				and ($status | floor) == $status
			then null | halt_error($status)
			else error("halt status must be a signed 32-bit integer")
			end;
		def halt_error($status): halt($status);
		null
	`)
	if err != nil {
		panic(err)
	}
	jqHaltDefinitions = query.FuncDefs

	Register(driver.Builtin{
		Name:              "jq",
		Handler:           HandleJQ,
		AllowsEmptyResult: true,
		Category:          driver.CategoryIO,
		Usage:             "jq <filter> <value>",
		Summary:           "Apply a jq filter to a value (assignable).",
	})
}

// HandleJQ runs a jq filter against a Value using an embedded gojq
// interpreter. It is the DSL's "higher-order ops over JSON-shaped
// data" primitive. Shape: jq <filter> <value>.
//
// The filter is a scalar (Word/Quoted/ScalarValue); the value may
// be scalar or structured. Multiple jq results are collected into
// a list Value; zero results yield a nil Value; a single result is
// returned directly. Numeric outputs from gojq are normalised to
// json.Number so downstream Scalar() and path access treat them
// like any other numeric value in the pipeline. Bool results get
// OriginBool so AsBool works on them for assertions.
func HandleJQ(c driver.Ctx) (runtime.Value, error) {
	args := c.Args
	if len(args) != 2 {
		// Users reaching for standalone jq reflexively include
		// output-formatting flags (-c, -r, --tab). Ours is
		// filter-only -- rendering is done by the consumer
		// (compact via "${...}" interpolation, indented via
		// the shell's auto-print). Surface that explicitly so
		// the user is not left guessing why -c was rejected.
		if flag, ok := firstFlagArg(args); ok {
			return runtime.Value{}, fmt.Errorf("usage: jq <filter> <value>; our jq is filter-only (no %q flag); use \"${expr}\" for compact JSON or run the real jq via [exec jq ...]", flag)
		}
		return runtime.Value{}, fmt.Errorf("usage: jq <filter> <value>")
	}
	filterText := driver.ArgText(args[0])
	query, err := gojq.Parse(filterText)
	if err != nil {
		return runtime.Value{}, fmt.Errorf("jq: parse filter: %w", err)
	}

	input, err := argToJQInput(args[1])
	if err != nil {
		return runtime.Value{}, fmt.Errorf("jq: %w", err)
	}
	if !hasFiniteJQNumbers(input) {
		return runtime.Value{}, errors.New("jq: input contains a number out of range")
	}

	if number, ok := jqNumericLiteral(query); ok {
		result, err := normaliseJQValue(number)
		if err != nil {
			return runtime.Value{}, err
		}
		return wrapJQResult(result), nil
	}

	query.FuncDefs = append(slices.Clone(jqHaltDefinitions), query.FuncDefs...)
	iter := query.Run(input)
	var results []any
	for {
		v, hasMore := iter.Next()
		if !hasMore {
			break
		}
		if halt, ok := v.(*gojq.HaltError); ok {
			return runtime.Value{}, fmt.Errorf("jq: halt error (status %d)", halt.ExitCode())
		}
		if iterErr, ok := v.(error); ok {
			return runtime.Value{}, fmt.Errorf("jq: %w", iterErr)
		}
		result, err := normaliseJQValue(v)
		if err != nil {
			return runtime.Value{}, err
		}
		results = append(results, result)
	}
	switch len(results) {
	case 0:
		return runtime.Value{}, nil
	case 1:
		return wrapJQResult(results[0]), nil
	default:
		return wrapJQResult(results), nil
	}
}

// jqNumericLiteral preserves the source decimal for a filter that consists
// solely of a finite decimal or exponent literal. gojq already preserves
// integer precision and continues to evaluate computations.
func jqNumericLiteral(query *gojq.Query) (json.Number, bool) {
	for query.Meta == nil && len(query.Imports) == 0 && len(query.FuncDefs) == 0 &&
		query.Term != nil && len(query.Term.SuffixList) == 0 {
		switch query.Term.Type {
		case gojq.TermTypeQuery:
			query = query.Term.Query
		case gojq.TermTypeNumber, gojq.TermTypeUnary:
			text := query.Term.String()
			return json.Number(text), !syntax.IsIntegralJSONNumber(text) && json.Valid([]byte(text))
		default:
			return "", false
		}
	}
	return "", false
}

// Integers must fit the shell limits. Decimal and exponent forms must also fit
// in a finite float64, including inside arrays and objects.
func hasFiniteJQNumbers(value any) bool {
	switch v := value.(type) {
	case float64:
		return !math.IsNaN(v) && !math.IsInf(v, 0)
	case json.Number:
		if !syntax.IsJSONNumber(v.String()) {
			return false
		}
		if strings.ContainsAny(v.String(), ".eE") {
			_, err := v.Float64()
			return err == nil
		}
	case []any:
		for _, item := range v {
			if !hasFiniteJQNumbers(item) {
				return false
			}
		}
	case map[string]any:
		for _, item := range v {
			if !hasFiniteJQNumbers(item) {
				return false
			}
		}
	}
	return true
}

// firstFlagArg returns the text of the first "-x" or "--long"
// argument in args, or ("", false) if none appear. Used to craft
// specific error messages when a user passes shell-jq-style flags
// to the filter-only HandleJQ.
func firstFlagArg(args []runtime.Arg) (string, bool) {
	for _, a := range args {
		text := driver.ArgText(a)
		if len(text) >= 2 && text[0] == '-' && text[1] != '0' && (text[1] < '0' || text[1] > '9') && text[1] != '.' {
			return text, true
		}
	}
	return "", false
}

// argToJQInput extracts a JSON-compatible any from a runtime.Arg.
// Structured args pass through as their Raw representation;
// scalar args are parsed as JSON text, matching the default
// behaviour of the standalone jq CLI (which reads stdin as JSON).
// A scalar that isn't valid JSON is an error -- users who want
// to pass a literal string wrap it in JSON quotes ('"hello"'
// rather than 'hello').
// argToJQInput honours the boundary invariant on ScalarValueArg:
//
//	User-written input is decoded from source text.
//	Shell-resolved input is passed as its original Value.
//
// WordArg and QuotedArg are user-typed tokens, so their text is
// parsed as JSON (a bareword `42` becomes the number 42, a
// quoted '"hello"' becomes the string "hello", and a bareword
// `hello` errors -- the user is telling jq it's JSON-shaped
// input). ScalarValueArg comes from variable expansion or
// thread/interp resolution; when it carries the originating
// Value (HasValue=true) we pass Value.Raw() through directly so
// strings, numbers, booleans, and structured-as-scalar values
// preserve their type without round-tripping through JSON text.
// Synthesised scalars without a backing Value (HasValue=false)
// fall back to the user-input path.
func argToJQInput(a runtime.Arg) (any, error) {
	switch v := a.(type) {
	case runtime.WordArg:
		return decodeJQScalar(v.Text)
	case runtime.QuotedArg:
		return decodeJQScalar(v.Text)
	case runtime.ScalarValueArg:
		if v.HasValue {
			return v.Value.Raw(), nil
		}
		return decodeJQScalar(v.Text)
	case runtime.StructuredValueArg:
		return v.Value.Raw(), nil
	case runtime.AdapterArg:
		return v.Value.Raw(), nil
	case runtime.NilArg, runtime.MissingArg:
		// The jq input boundary represents missing shell values as JSON null.
		return nil, nil
	default:
		return nil, fmt.Errorf("unsupported input type %T", a)
	}
}

// decodeJQScalar parses a scalar as a single JSON value. Numbers
// come back as json.Number so Value.Scalar() renders them
// losslessly; trailing data after the value is rejected so sloppy
// inputs fail fast.
func decodeJQScalar(text string) (any, error) {
	dec := json.NewDecoder(strings.NewReader(text))
	dec.UseNumber()
	var v any
	if err := dec.Decode(&v); err != nil {
		return nil, fmt.Errorf("input is not valid JSON: %w", err)
	}
	if err := dec.Decode(new(any)); err != io.EOF {
		return nil, fmt.Errorf("input is not valid JSON: trailing data after value")
	}

	// Token iteration sees object members that Decode overwrote.
	tokens := json.NewDecoder(strings.NewReader(text))
	tokens.UseNumber()
	for {
		token, err := tokens.Token()
		if err == io.EOF {
			break
		}
		if err != nil {
			return nil, fmt.Errorf("input is not valid JSON: %w", err)
		}
		if !hasFiniteJQNumbers(token) {
			return nil, errors.New("input contains a number out of range")
		}
	}
	return v, nil
}

// normaliseJQValue converts engine results into the shell's JSON value domain.
func normaliseJQValue(x any) (any, error) {
	switch v := x.(type) {
	case int:
		return canonicalJQNumber(strconv.Itoa(v))
	case int64:
		return canonicalJQNumber(strconv.FormatInt(v, 10))
	case *big.Int:
		return canonicalJQNumber(v.String())
	case float64:
		return canonicalJQNumber(strconv.FormatFloat(v, 'f', -1, 64))
	case json.Number:
		return canonicalJQNumber(v.String())
	case []any:
		out := make([]any, len(v))
		for i, item := range v {
			normalised, err := normaliseJQValue(item)
			if err != nil {
				return nil, err
			}
			out[i] = normalised
		}
		return out, nil
	case map[string]any:
		out := make(map[string]any, len(v))
		for key, item := range v {
			normalised, err := normaliseJQValue(item)
			if err != nil {
				return nil, err
			}
			out[key] = normalised
		}
		return out, nil
	default:
		return v, nil
	}
}

func canonicalJQNumber(text string) (json.Number, error) {
	number, ok := syntax.CanonicalNumber(text)
	if !ok || !hasFiniteJQNumbers(json.Number(text)) {
		return "", errors.New("jq: JSON output contains a non-finite number or a number out of range")
	}
	return json.Number(number), nil
}

// wrapJQResult turns a single jq output into a runtime.Value,
// preferring the most specific origin kind so assertions and
// other origin-aware consumers see the shape they expect: bool
// -> OriginBool, scalar -> OriginScalar, structured ->
// OriginUnknown.
func wrapJQResult(x any) runtime.Value {
	if x == nil {
		// jq produced an explicit null (for example, ".name"
		// against an object without a name field). Return a
		// present null rather than a zero Value so downstream
		// substitution, assignment, interpolation, and
		// comparisons treat it as a real value.
		return runtime.NullValue()
	}
	if b, ok := x.(bool); ok {
		return runtime.BoolValue(b)
	}
	v := runtime.ValueFromAny(x)
	if v.IsScalar() {
		return v.WithKind(semantics.OriginScalar)
	}
	return v
}
