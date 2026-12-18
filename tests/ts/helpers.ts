import { expect } from 'bun:test';

export function roundTrip<T extends { pack(): number[] }>(
    value: T,
    unpack: (bytes: number[]) => [T, Error | null],
): void {
    const [result, error] = unpack(value.pack());
    expect(error).toBeNull();
    expect(result).toEqual(value);
}
