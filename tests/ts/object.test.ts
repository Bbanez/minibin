import { expect, test } from 'bun:test';
import { ObjectProps, ObjectValue } from '../dist/ts/minibin_generated';
import { roundTrip } from './helpers';

test('object properties round trip', () => {
    roundTrip(
        new ObjectProps({
            value: new ObjectValue({ name: 'origin' }),
            optional: new ObjectValue({ name: 'destination' }),
            values: [
                new ObjectValue({ name: 'first' }),
                new ObjectValue({ name: 'second' }),
            ],
            optionalValues: [new ObjectValue({ name: 'optional' })],
        }),
        ObjectProps.unpack,
    );
});

test('object copy with absent optional', () => {
    const value = ObjectProps.newEmpty();
    value.value.name = 'original';
    const copy = value.copy();
    copy.value.name = 'copy';
    expect(value.value.name).toBe('original');
    expect(copy.optional).toBeUndefined();
});
