import { test } from 'bun:test';
import { I64Props } from '../dist/ts/minibin_generated';
import { roundTrip } from './helpers';

test('i64 properties round trip', () => {
    roundTrip(
        new I64Props({
            value: -9000000000000n,
            optional: 9000000000000n,
            values: [-9000000000n, 0n, 9000000000n],
            optionalValues: [-7n, 7n],
        }),
        I64Props.unpack,
    );
});
