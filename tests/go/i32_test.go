package gotests

import (
	"testing"

	m "github.com/bbanez/minibin/tests/dist/go"
)

func TestI32PropsRoundTrip(t *testing.T) {
	value := &m.I32Props{
		Value:          -2000000000,
		Optional:       ptr(int32(2000000000)),
		Values:         []int32{-1, 0, 1},
		OptionalValues: []*int32{ptr(int32(-42)), ptr(int32(42))},
	}
	roundTrip(t, value, m.I32PropsUnpack)
}
