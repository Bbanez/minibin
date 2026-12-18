import { expect, test } from 'bun:test';
import { EnumProps, Minibin } from '../dist/ts/minibin_generated';
import { roundTrip } from './helpers';

test('enum properties round trip', () => {
    roundTrip(
        new EnumProps({ value: 'in_review', values: ['low', 'critical'] }),
        EnumProps.unpack,
    );
});

test('rejects unknown enum values', () => {
    const payload: number[] = [];
    Minibin.packEnum(payload, 'missing', 0);
    const [, error] = EnumProps.unpack(payload);
    expect(error).toBeInstanceOf(Error);
});

test('enum uses wire tag 10', () => {
    const packed = new EnumProps({ value: 'draft', values: [] }).pack();
    expect(packed.slice(0, 2)).toEqual([0, 10]);
});
