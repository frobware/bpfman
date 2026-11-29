package syntax

import (
	"encoding/json"
	"strconv"
	"strings"
)

const (
	maxNumberBytes       = 16384
	maxCoefficientDigits = 4096
	maxDecimalExponent   = 4096
)

// DecimalParts returns the signed coefficient and exponent of a supported JSON
// number. Nonzero coefficients have no trailing zeroes.
func DecimalParts(text string) (string, int, bool) {
	if len(text) == 0 || len(text) > maxNumberBytes || strings.TrimSpace(text) != text ||
		(text[0] != '-' && (text[0] < '0' || text[0] > '9')) || !json.Valid([]byte(text)) {
		return "", 0, false
	}
	mantissa := text
	power := 0
	if i := strings.IndexAny(text, "eE"); i >= 0 {
		var err error
		power, err = strconv.Atoi(text[i+1:])
		if err != nil || power < -maxDecimalExponent || power > maxDecimalExponent {
			return "", 0, false
		}
		mantissa = text[:i]
	}
	whole, fraction, _ := strings.Cut(strings.TrimPrefix(mantissa, "-"), ".")
	digits := strings.TrimLeft(whole+fraction, "0")
	if digits == "" {
		return "0", 0, true
	}
	coefficient := strings.TrimRight(digits, "0")
	power += len(digits) - len(coefficient) - len(fraction)
	if len(coefficient) > maxCoefficientDigits || power < -maxDecimalExponent || power > maxDecimalExponent {
		return "", 0, false
	}
	if strings.HasPrefix(mantissa, "-") {
		coefficient = "-" + coefficient
	}
	return coefficient, power, true
}

// IsJSONNumber reports whether text is a supported shell number.
func IsJSONNumber(text string) bool {
	_, _, ok := DecimalParts(text)
	return ok
}

// CanonicalNumber renders a supported number in plain decimal notation.
func CanonicalNumber(text string) (string, bool) {
	coefficient, exponent, ok := DecimalParts(text)
	if !ok {
		return "", false
	}
	if exponent >= 0 {
		return coefficient + strings.Repeat("0", exponent), true
	}
	digits := strings.TrimPrefix(coefficient, "-")
	sign := coefficient[:len(coefficient)-len(digits)]
	point := len(digits) + exponent
	if point > 0 {
		return sign + digits[:point] + "." + digits[point:], true
	}
	return sign + "0." + strings.Repeat("0", -point) + digits, true
}
