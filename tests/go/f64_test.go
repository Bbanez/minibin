package gotests

import (
	"testing"

	m "github.com/bbanez/minibin/tests/dist/go"
)

func TestF64PropsRoundTrip(t *testing.T) {
	value := &m.F64Props{
		Value:          -987654.12345,
		Optional:       ptr(0.1256),
		Values:         []float64{-1.23456, 0, 9.87654},
		OptionalValues: []*float64{ptr(12.34)},
	}
	roundTrip(t, value, m.F64PropsUnpack)
}
