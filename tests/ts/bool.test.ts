import { test } from 'bun:test';
import { BoolProps } from '../dist/ts/minibin_generated';
import { roundTrip } from './helpers';

test('boolean properties round trip', () => {
    roundTrip(
        new BoolProps({
            value: true,
            optional: false,
            values: [true, false, true],
            optionalValues: [false, true],
        }),
        BoolProps.unpack,
    );
});
