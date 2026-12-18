import { test } from 'bun:test';
import { F32Props } from '../dist/ts/minibin_generated';
import { roundTrip } from './helpers';

test('f32 properties round trip', () => {
    roundTrip(
        new F32Props({
            value: -123.45,
            optional: 0.12345,
            values: [-2.5, 0, 3.125],
            optionalValues: [-1.2, 4.5],
        }),
        F32Props.unpack,
    );
});
