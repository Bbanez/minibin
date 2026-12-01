package gotests

import (
	"testing"

	m "github.com/bbanez/minibin/tests/dist/go"
)

func TestBytesPropsRoundTrip(t *testing.T) {
	tests := []struct {
		name  string
		value *m.BytesProps
	}{
		{
			name:  "required",
			value: &m.BytesProps{Value: []byte{0, 1, 127, 128, 255}},
		},
		{
			name:  "optional",
			value: &m.BytesProps{Optional: ptr([]byte{9, 8, 7})},
		},
		{
			name:  "array",
			value: &m.BytesProps{Values: [][]byte{{}, {1}, {2, 3, 4}}},
		},
		{
			name:  "optional array",
			value: &m.BytesProps{OptionalValues: []*[]byte{ptr([]byte{5, 6})}},
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			roundTrip(t, tt.value, m.BytesPropsUnpack)
		})
	}
}
