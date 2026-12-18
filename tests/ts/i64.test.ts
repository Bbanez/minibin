import { test } from 'bun:test';
import { I64Props } from '../dist/ts/minibin_generated';
import { roundTrip } from './helpers';

test('i64 properties round trip', () => {
    roundTrip(
        new I64Props({
            value: -9000000000000,
            optional: 9000000000000,
            values: [-9000000000, 0, 9000000000],
            optionalValues: [-7, 7],
        }),
        I64Props.unpack,
    );
});
