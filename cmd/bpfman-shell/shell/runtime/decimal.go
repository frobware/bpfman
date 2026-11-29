package runtime

import (
	"encoding/json"
	"fmt"
	"math/big"

	"github.com/bpfman/bpfman/cmd/bpfman-shell/shell/semantics"
	"github.com/bpfman/bpfman/cmd/bpfman-shell/shell/syntax"
)

func decimalOperand(value Value) (*big.Rat, error) {
	if compareKind(value) != "number" {
		return nil, fmt.Errorf("operand is not numeric")
	}
	text, err := value.Scalar()
	if err != nil {
		return nil, err
	}
	if !syntax.IsJSONNumber(text) {
		return nil, fmt.Errorf("numeric operand exceeds the representable range")
	}
	number, ok := new(big.Rat).SetString(text)
	if !ok {
		return nil, fmt.Errorf("operand is not numeric")
	}
	return number, nil
}

func decimalResult(number *big.Rat) (Value, error) {
	places, exact := number.FloatPrec()
	if !exact {
		return Value{}, fmt.Errorf("division has no exact finite decimal result")
	}
	text := number.FloatString(places)
	if !syntax.IsJSONNumber(text) {
		return Value{}, fmt.Errorf("numeric result exceeds the representable range")
	}
	return Value{v: json.Number(text), kind: semantics.OriginScalar}, nil
}

func evalArithmetic(op string, left, right Value) (Value, error) {
	a, err := decimalOperand(left)
	if err != nil {
		return Value{}, fmt.Errorf("arithmetic %s: left %w", op, err)
	}
	b, err := decimalOperand(right)
	if err != nil {
		return Value{}, fmt.Errorf("arithmetic %s: right %w", op, err)
	}

	switch op {
	case "+":
		a.Add(a, b)
	case "-":
		a.Sub(a, b)
	case "*":
		a.Mul(a, b)
	case "/", "%":
		if b.Sign() == 0 {
			return Value{}, fmt.Errorf("division by zero")
		}
		if op == "/" {
			a.Quo(a, b)
		} else {
			quotient := new(big.Rat).Quo(a, b)
			integer := new(big.Int).Quo(quotient.Num(), quotient.Denom())
			a.Sub(a, b.Mul(b, quotient.SetInt(integer)))
		}
	default:
		return Value{}, fmt.Errorf("unknown arithmetic operator %q", op)
	}
	return decimalResult(a)
}
