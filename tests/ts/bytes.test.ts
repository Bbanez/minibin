import { test } from 'bun:test';
import { BytesProps } from '../dist/ts/minibin_generated';
import { roundTrip } from './helpers';

test.each([
    ['required', { value: [0, 1, 127, 128, 255] }],
    ['optional', { optional: [9, 8, 7] }],
    ['array', { values: [[], [1], [2, 3, 4]] }],
    ['optional array', { optionalValues: [[5, 6]] }],
])('bytes properties round trip: %s', (_name, fields) => {
    const value = Object.assign(BytesProps.newEmpty(), fields);
    roundTrip(value, BytesProps.unpack);
});
