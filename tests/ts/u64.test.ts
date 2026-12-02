import { test } from 'bun:test';
import { U64Props } from '../dist/ts/minibin_generated';
import { roundTrip } from './helpers';

test('u64 properties round trip', () => {
    const obj = new U64Props({
        value: Date.now(),
        optional: 99,
        values: [0, 1, 9000000000000],
        optionalValues: [11],
    });
    roundTrip(obj, U64Props.unpack);
});
