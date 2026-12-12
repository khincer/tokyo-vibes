export function formatMoney(cents: number, currency: string): string {
    try {
        return new Intl.NumberFormat(undefined, { style: 'currency', currency }).format(cents / 100);
    } catch (error) {
        if (!(error instanceof RangeError)) throw error;
        return `${(cents / 100).toFixed(2)} ${currency}`;
    }
}
