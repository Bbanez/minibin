package gotests

import (
	"testing"
	"time"

	m "github.com/bbanez/minibin/tests/dist/go"
)

func TestU64PropsRoundTrip(t *testing.T) {
	cs := uint64(time.Now().Unix())
	value := &m.U64Props{
		Value:          cs,
		Optional:       ptr(uint64(99)),
		Values:         []uint64{0, 1, 9000000000000},
		OptionalValues: []*uint64{ptr(uint64(11))},
	}
	roundTrip(t, value, m.U64PropsUnpack)
}
