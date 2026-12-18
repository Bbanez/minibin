package gotests

import (
	"testing"

	m "github.com/bbanez/minibin/tests/dist/go"
)

func TestU32PropsRoundTrip(t *testing.T) {
	value := &m.U32Props{
		Value:          4294967295,
		Optional:       ptr(uint32(42)),
		Values:         []uint32{0, 1, 4294967295},
		OptionalValues: []*uint32{ptr(uint32(9))},
	}
	roundTrip(t, value, m.U32PropsUnpack)
}
