import { expect, test } from 'bun:test';
import { Minibin, StringProps } from '../dist/ts/minibin_generated';
import { roundTrip } from './helpers';

test('string properties round trip', () => {
    roundTrip(
        new StringProps({
            value: 'document-001',
            optional: 'title',
            values: ['primary', 'backup'],
            optionalValues: ['legacy'],
        }),
        StringProps.unpack,
    );
});

test('string accessors, mutation, and copy', () => {
    const value = new StringProps({
        value: 'before',
        optional: undefined,
        values: ['first'],
        optionalValues: undefined,
    });
    value.setValue('after');
    value.setOptional('title');
    value.setValues(['updated', 'aliases']);
    expect(value.getValue()).toBe('after');
    expect(value.getOptional()).toBe('title');
    expect(value.getValues()).toEqual(['updated', 'aliases']);

    const copy = value.copy();
    copy.values[0] = 'copy-only';
    copy.setValue('copy');
    expect(value.getValue()).toBe('after');
    expect(value.values[0]).toBe('updated');
    roundTrip(value, StringProps.unpack);
});

const mismatchedType: number[] = [];
Minibin.packInt32(mismatchedType, 1, 0);
test.each([
    ['missing type', [0]],
    ['missing string length', [0, 1]],
    ['truncated string', [0, 1, 1, 2, 120]],
    ['oversized int32', [0, 2, 9, 0, 0, 0, 0, 0]],
    ['missing bool value', [0, 8]],
    ['mismatched type', mismatchedType],
])('rejects malformed string payload: %s', (_name, payload) => {
    const [, error] = StringProps.unpack(payload);
    expect(error).toBeInstanceOf(Error);
});

test('string JSON escapes strings', () => {
    const value = StringProps.newEmpty();
    value.value = 'quote: " and control: \x01';
    expect(JSON.parse(value.toJson()).value).toBe(value.value);
});
