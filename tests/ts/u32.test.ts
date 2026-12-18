import { test } from 'bun:test';
import { U32Props } from '../dist/ts/minibin_generated';
import { roundTrip } from './helpers';

test('u32 properties round trip', () => {
    roundTrip(
        new U32Props({
            value: 4294967295,
            optional: 42,
            values: [0, 1, 4294967295],
            optionalValues: [9],
        }),
        U32Props.unpack,
    );
});
