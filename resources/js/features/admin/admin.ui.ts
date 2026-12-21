const focus = 'focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-shop-accent';
const button =
    'inline-flex min-h-11 cursor-pointer items-center justify-center rounded-lg px-4 py-2 text-sm font-semibold disabled:cursor-wait disabled:opacity-70 ' +
    focus;

export const dialogActions = 'sticky bottom-0 z-10 flex flex-wrap items-center gap-2 bg-shop-surface py-2';
export const primaryButton = button + ' bg-shop-accent text-white hover:bg-shop-accent-hover';
export const secondaryButton = button + ' border border-shop-control bg-shop-surface text-shop-ink hover:bg-shop-tint';
export const dangerButton = button + ' border border-shop-error bg-shop-surface text-shop-error hover:bg-shop-error-bg';
export const inputClass =
    'min-h-11 w-full rounded-lg border border-shop-control bg-shop-surface px-3 py-2 text-base text-shop-ink aria-invalid:border-shop-error ' +
    focus;
export const checkboxClass = 'size-5 accent-shop-accent ' + focus;
export const fieldClass = 'grid min-w-0 gap-1.5';
export const panelClass = 'rounded-2xl border border-shop-line bg-shop-surface';
export const textLink =
    'inline-flex min-h-11 items-center rounded-lg font-semibold text-shop-accent underline-offset-4 hover:underline ' +
    focus;

export function isoOrderDate(date: string): string {
    return date.replace(' ', 'T').replace(/([+-]\d{2})$/, '$1:00');
}

export function formatOrderDate(date: string): string {
    const value = new Date(isoOrderDate(date));
    return Number.isNaN(value.getTime())
        ? date
        : new Intl.DateTimeFormat(undefined, { dateStyle: 'medium', timeStyle: 'short' }).format(value);
}
