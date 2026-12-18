package gotests

import (
	"testing"

	m "github.com/bbanez/minibin/tests/dist/go"
)

func TestEnumPropsRoundTrip(t *testing.T) {
	value := &m.EnumProps{
		Value:  m.LIFECYCLE_IN_REVIEW,
		Values: []m.Priority{m.PRIORITY_LOW, m.PRIORITY_CRITICAL},
	}
	roundTrip(t, value, m.EnumPropsUnpack)
}

func TestEnumPropsRejectsUnknownValue(t *testing.T) {
	if _, err := m.EnumPropsUnpack(m.PackEnum("missing", 0), nil); err == nil {
		t.Fatal("expected unknown enum value to fail")
	}
}

func TestEnumPropsUsesEnumWireTag(t *testing.T) {
	packed := (&m.EnumProps{Value: m.LIFECYCLE_DRAFT}).Pack()
	if len(packed) < 2 || packed[0] != 0 || packed[1] != 10 {
		t.Fatalf("expected enum wire tag 10, got payload %v", packed)
	}
}
