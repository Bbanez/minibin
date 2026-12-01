package gotests

import (
	"encoding/json"
	"reflect"
	"testing"

	m "github.com/bbanez/minibin/tests/dist/go"
)

func TestStringPropsRoundTrip(t *testing.T) {
	value := &m.StringProps{
		Value:          "document-001",
		Optional:       ptr("title"),
		Values:         []string{"primary", "backup"},
		OptionalValues: []*string{ptr("legacy")},
	}
	roundTrip(t, value, m.StringPropsUnpack)
}

func TestStringPropsAccessorsMutationAndCopy(t *testing.T) {
	value := &m.StringProps{
		Value:  "before",
		Values: []string{"first"},
	}

	value.SetValue("after")
	value.SetOptional(ptr("title"))
	value.SetValues([]string{"updated", "aliases"})
	if value.GetValue() != "after" ||
		*value.GetOptional() != "title" ||
		!reflect.DeepEqual(value.GetValues(), []string{"updated", "aliases"}) {
		t.Fatal("accessor mutation was not retained")
	}

	copy := value.Copy()
	copy.Values[0] = "copy-only"
	copy.SetValue("copy")
	if value.GetValue() != "after" || value.Values[0] != "updated" {
		t.Fatal("copy mutation changed the original")
	}

	roundTrip(t, value, m.StringPropsUnpack)
}

func TestStringPropsRejectsMalformedPayloads(t *testing.T) {
	tests := []struct {
		name    string
		payload []byte
	}{
		{"missing type", []byte{0}},
		{"missing string length", []byte{0, 1}},
		{"truncated string", []byte{0, 1, 1, 2, 'x'}},
		{"oversized int32", []byte{0, 2, 9, 0, 0, 0, 0, 0}},
		{"missing bool value", []byte{0, 8}},
		{"mismatched type", m.PackInt32(1, 0)},
	}
	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			defer func() {
				if r := recover(); r != nil {
					t.Errorf("unpack panicked for malformed payload %v: %v", tt.payload, r)
				}
			}()
			if _, err := m.StringPropsUnpack(tt.payload, nil); err == nil {
				t.Errorf("expected malformed payload %v to fail", tt.payload)
			}
		})
	}
}

func TestStringPropsToJsonEscapesStrings(t *testing.T) {
	value := &m.StringProps{Value: "quote: \" and control: \x01"}
	var decoded map[string]any
	if err := json.Unmarshal([]byte(value.ToJson()), &decoded); err != nil {
		t.Fatalf("ToJson returned invalid JSON: %v", err)
	}
	if decoded["value"] != value.Value {
		t.Fatalf("JSON value mismatch: %#v", decoded)
	}
}
