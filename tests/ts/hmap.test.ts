import { test } from 'bun:test';
import { Attachment, HMapTest } from '../dist/ts/minibin_generated';
import { roundTrip } from './helpers';

const attachment = Attachment.newEmpty();
attachment.fileName = 'report';

test.each([
    ['string', { st: { a: 'value' } }],
    ['optional string', { sto: { a: 'value' } }],
    ['i32', { i32: { a: -42 } }],
    ['optional i32', { i32o: { a: -42 } }],
    ['i64', { i64: { a: -9000000000n } }],
    ['optional i64', { i64o: { a: -9000000000n } }],
    ['u32', { u32: { a: 4294967295 } }],
    ['optional u32', { u32o: { a: 42 } }],
    ['u32 array', { u32a: { a: 42 } }],
    ['optional u32 array', { u32ao: { a: 42 } }],
    ['object', { o: { a: attachment } }],
])('map properties round trip: %s', (_name, fields) => {
    const value = Object.assign(HMapTest.newEmpty(), fields);
    roundTrip(value, HMapTest.unpack);
});
