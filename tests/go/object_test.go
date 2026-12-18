package gotests

import (
	"testing"

	m "github.com/bbanez/minibin/tests/dist/go"
)

func TestObjectPropsRoundTrip(t *testing.T) {
	value := &m.ObjectProps{
		Value:          m.ObjectValue{Name: "origin"},
		Optional:       &m.ObjectValue{Name: "destination"},
		Values:         []*m.ObjectValue{{Name: "first"}, {Name: "second"}},
		OptionalValues: []*m.ObjectValue{{Name: "optional"}},
	}
	roundTrip(t, value, m.ObjectPropsUnpack)
}

func TestObjectPropsCopyWithAbsentOptional(t *testing.T) {
	defer func() {
		if r := recover(); r != nil {
			t.Errorf("copy with absent optional object panicked: %v", r)
		}
	}()
	value := &m.ObjectProps{Value: m.ObjectValue{Name: "original"}}
	copy := value.Copy()
	copy.Value.Name = "copy"
	if value.Value.Name != "original" || copy.Optional != nil {
		t.Fatal("copy changed the original or its absent optional value")
	}
}
