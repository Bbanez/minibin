import { test } from 'bun:test';
import { F64Props } from '../dist/ts/minibin_generated';
import { roundTrip } from './helpers';

test('f64 properties round trip', () => {
    roundTrip(
        new F64Props({
            value: -987654.1234567,
            optional: 0.1256,
            values: [-1.234567, 0, 9.876543],
            optionalValues: [12.34],
        }),
        F64Props.unpack,
    );
});
