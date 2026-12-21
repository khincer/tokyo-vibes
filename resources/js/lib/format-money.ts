export function formatMoney(cents: number, currency: string): string {
    if (currency === 'NIO') {
        const amount = (Math.abs(cents) / 100).toLocaleString('es-NI', {
            minimumFractionDigits: 2,
            maximumFractionDigits: 2,
        });
        return (cents < 0 ? '-C$' : 'C$') + amount;
    }
    try {
        return new Intl.NumberFormat(undefined, { style: 'currency', currency }).format(cents / 100);
    } catch (error) {
        if (!(error instanceof RangeError)) throw error;
        return `${(cents / 100).toFixed(2)} ${currency}`;
    }
}
