package builtins

import (
	"encoding/json"
	"fmt"

	"github.com/bpfman/bpfman/cmd/bpfman-shell/driver"
	"github.com/bpfman/bpfman/cmd/bpfman-shell/shell/runtime"
	"github.com/bpfman/bpfman/cmd/bpfman-shell/shell/semantics"
	"github.com/bpfman/bpfman/cmd/bpfman-shell/shell/syntax"
)

func init() {
	Register(driver.Builtin{
		Name: "decimal", Handler: decimal, Category: driver.CategoryIO,
		Usage: "decimal <text>", Summary: "Parse text as an exact decimal number.",
	})
}

func decimal(c driver.Ctx) (runtime.Value, error) {
	if len(c.Args) != 1 {
		return runtime.Value{}, fmt.Errorf("usage: decimal <text>")
	}
	var text string
	switch arg := c.Args[0].(type) {
	case runtime.WordArg:
		text = arg.Text
	case runtime.QuotedArg:
		text = arg.Text
	case runtime.ScalarValueArg:
		if s, ok := arg.Value.Raw().(string); ok {
			text = s
		} else {
			return runtime.Value{}, fmt.Errorf("decimal: expected a string")
		}
	default:
		return runtime.Value{}, fmt.Errorf("decimal: expected a string")
	}
	number, ok := syntax.CanonicalNumber(text)
	if !ok {
		return runtime.Value{}, fmt.Errorf("decimal: invalid or out-of-range number %q", text)
	}
	return runtime.ValueFromAny(json.Number(number)).WithKind(semantics.OriginScalar), nil
}
