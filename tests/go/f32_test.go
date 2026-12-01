package gotests

import (
	"testing"

	m "github.com/bbanez/minibin/tests/dist/go"
)

func TestF32PropsRoundTrip(t *testing.T) {
	value := &m.F32Props{
		Value:          -123.45,
		Optional:       ptr(float32(0.12345)),
		Values:         []float32{-2.5, 0, 3.125},
		OptionalValues: []*float32{ptr(float32(-1.2)), ptr(float32(4.5))},
	}
	roundTrip(t, value, m.F32PropsUnpack)
}
