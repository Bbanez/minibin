package gotests

import (
	"testing"

	m "github.com/bbanez/minibin/tests/dist/go"
)

func TestHMapPropsRoundTrip(t *testing.T) {
	tests := []struct {
		name  string
		value *m.HMapTest
	}{
		{
			name:  "string",
			value: &m.HMapTest{St: map[string]string{"a": "value"}},
		},
		{
			name:  "optional string",
			value: &m.HMapTest{Sto: ptr(map[string]string{"a": "value"})},
		},
		{
			name:  "i32",
			value: &m.HMapTest{I32: map[string]int32{"a": -42}},
		},
		{
			name:  "optional i32",
			value: &m.HMapTest{I32o: ptr(map[string]int32{"a": -42})},
		},
		{
			name:  "i64",
			value: &m.HMapTest{I64: map[string]int64{"a": -9000000000}},
		},
		{
			name:  "optional i64",
			value: &m.HMapTest{I64o: ptr(map[string]int64{"a": -9000000000})},
		},
		{
			name:  "u32",
			value: &m.HMapTest{U32: map[string]uint32{"a": 4294967295}},
		},
		{
			name:  "optional u32",
			value: &m.HMapTest{U32o: ptr(map[string]uint32{"a": 42})},
		},
		{
			name:  "u32 array",
			value: &m.HMapTest{U32a: map[string]uint32{"a": 42}},
		},
		{
			name:  "optional u32 array",
			value: &m.HMapTest{U32ao: ptr(map[string]uint32{"a": 42})},
		},
		{
			name:  "object",
			value: &m.HMapTest{O: ptr(map[string]m.Attachment{"a": {FileName: "report"}})},
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			roundTrip(t, tt.value, m.HMapTestUnpack)
		})
	}
}
