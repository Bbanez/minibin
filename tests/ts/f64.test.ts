import { test } from 'bun:test';
import { F64Props } from '../dist/ts/minibin_generated';
import { roundTrip } from './helpers';

test('f64 properties round trip', () => {
    const obj = new F64Props({
        value: -987654.12345,
        optional: 0.1256,
        values: [-1.23456, 0, 9.87654],
        optionalValues: [12.34],
    });
    roundTrip(obj, F64Props.unpack);
});
