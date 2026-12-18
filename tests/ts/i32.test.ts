import { test } from 'bun:test';
import { I32Props } from '../dist/ts/minibin_generated';
import { roundTrip } from './helpers';

test('i32 properties round trip', () => {
    roundTrip(
        new I32Props({
            value: -2000000000,
            optional: 2000000000,
            values: [-1, 0, 1],
            optionalValues: [-42, 42],
        }),
        I32Props.unpack,
    );
});
