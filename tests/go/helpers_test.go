package gotests

import (
	"reflect"
	"testing"
)

func ptr[T any](value T) *T {
	return &value
}

func roundTrip[T interface{ Pack() []byte }](
	t *testing.T,
	want T,
	unpack func([]byte, *string) (T, error),
) {
	t.Helper()
	defer func() {
		if r := recover(); r != nil {
			t.Errorf("round trip panicked: %v", r)
		}
	}()
	got, err := unpack(want.Pack(), nil)
	if err != nil {
		t.Fatalf("unpack: %v", err)
	}
	if !reflect.DeepEqual(want, got) {
		t.Errorf("round trip mismatch\nwant: %#v\n got: %#v", want, got)
	}
}
