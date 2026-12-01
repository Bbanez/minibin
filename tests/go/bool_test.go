package gotests

import (
	"testing"

	m "github.com/bbanez/minibin/tests/dist/go"
)

func TestBoolPropsRoundTrip(t *testing.T) {
	value := &m.BoolProps{
		Value:          true,
		Optional:       ptr(false),
		Values:         []bool{true, false, true},
		OptionalValues: []*bool{ptr(false), ptr(true)},
	}
	roundTrip(t, value, m.BoolPropsUnpack)
}
