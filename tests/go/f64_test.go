package gotests

import (
	"testing"

	m "github.com/bbanez/minibin/tests/dist/go"
)

func TestF64PropsRoundTrip(t *testing.T) {
	value := &m.F64Props{
		Value:          -987654.1234567,
		Optional:       ptr(0.1256),
		Values:         []float64{-1.234567, 0, 9.876543},
		OptionalValues: []*float64{ptr(12.34)},
	}
	roundTrip(t, value, m.F64PropsUnpack)
}
