/** The reference shoppers read out; the admin search accepts it with or without dashes. */
export function shortReference(orderNumber: string): string {
    return orderNumber.replace(/^TV-([0-9a-f]{4})([0-9a-f]{4})[0-9a-f]{24}$/, (_, first: string, second: string) =>
        `TV-${first}-${second}`.toUpperCase(),
    );
}
