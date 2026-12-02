import { test } from 'bun:test';
import { U64Props } from '../dist/ts/minibin_generated';
import { roundTrip } from './helpers';

test('u64 properties round trip', () => {
    const obj = new U64Props({
        value: BigInt(Date.now()),
        optional: 99n,
        values: [0n, 1n, 9000000000000n],
        optionalValues: [11n],
    });
    roundTrip(obj, U64Props.unpack);
});
