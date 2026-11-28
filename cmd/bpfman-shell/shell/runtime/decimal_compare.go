package runtime

import (
	"cmp"
	"fmt"
	"math/big"
	"strings"

	"github.com/bpfman/bpfman/cmd/bpfman-shell/shell/syntax"
)

// comparisonDecimal represents a normalized decimal as a sign, a magnitude
// in [0.1, 1) given by digits, and a power of ten. Zero has sign 0.
type comparisonDecimal struct {
	sign   int
	digits string
	power  *big.Int
}

func parseComparisonDecimal(text, side string) (comparisonDecimal, error) {
	if !syntax.IsJSONNumber(text) {
		return comparisonDecimal{}, fmt.Errorf("%s operand %q is not numeric", side, text)
	}
	mantissa, exponent := text, "0"
	if i := strings.IndexAny(text, "eE"); i >= 0 {
		mantissa, exponent = text[:i], text[i+1:]
	}
	unsigned, negative := strings.CutPrefix(mantissa, "-")
	whole, fraction, _ := strings.Cut(unsigned, ".")
	digits := strings.TrimLeft(whole+fraction, "0")
	if digits == "" {
		return comparisonDecimal{}, nil
	}
	power, ok := new(big.Int).SetString(exponent, 10)
	if !ok {
		return comparisonDecimal{}, fmt.Errorf("%s operand %q is not numeric", side, text)
	}
	power.Add(power, big.NewInt(int64(len(digits)-len(fraction))))
	sign := 1
	if negative {
		sign = -1
	}
	return comparisonDecimal{sign, strings.TrimRight(digits, "0"), power}, nil
}

func (a comparisonDecimal) compare(b comparisonDecimal) int {
	if a.sign != b.sign || a.sign == 0 {
		return cmp.Compare(a.sign, b.sign)
	}
	order := a.power.Cmp(b.power)
	if order == 0 {
		// With trailing zeroes removed, lexicographic order is decimal order.
		order = strings.Compare(a.digits, b.digits)
	}
	return a.sign * order
}
