import { expect, test } from 'bun:test';
import { StringProps } from '../dist/ts/minibin_generated';
import { roundTrip } from './helpers';

test('string properties round trip', () => {
    roundTrip(
        new StringProps({
            value: 'document-001',
            optional: 'title',
            values: ['primary', 'backup'],
            optionalValues: ['legacy'],
        }),
        StringProps.unpack,
    );
});

test('string accessors, mutation, and copy', () => {
    const value = new StringProps({
        value: 'before',
        optional: undefined,
        values: ['first'],
        optionalValues: undefined,
    });
    value.setValue('after');
    value.setOptional('title');
    value.setValues(['updated', 'aliases']);
    expect(value.getValue()).toBe('after');
    expect(value.getOptional()).toBe('title');
    expect(value.getValues()).toEqual(['updated', 'aliases']);

    const copy = value.copy();
    copy.values[0] = 'copy-only';
    copy.setValue('copy');
    expect(value.getValue()).toBe('after');
    expect(value.values[0]).toBe('updated');
    roundTrip(value, StringProps.unpack);
});

test('string JSON escapes strings', () => {
    const value = StringProps.newEmpty();
    value.value = 'quote: " and control: \x01';
    console.log(value.toJson());
    expect(JSON.parse(value.toJson()).value).toBe(value.value);
});
