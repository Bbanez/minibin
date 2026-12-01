package gotests

import (
	"testing"

	m "github.com/bbanez/minibin/tests/dist/go"
)

func TestI64PropsRoundTrip(t *testing.T) {
	value := &m.I64Props{
		Value:          -9000000000000,
		Optional:       ptr(int64(9000000000000)),
		Values:         []int64{-9000000000, 0, 9000000000},
		OptionalValues: []*int64{ptr(int64(-7)), ptr(int64(7))},
	}
	roundTrip(t, value, m.I64PropsUnpack)
}
