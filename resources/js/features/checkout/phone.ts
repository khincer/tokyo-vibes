export const phoneHint = '8 digits, such as 8812 3456.';

/** Mirrors the server rule, so the shopper hears about it before the review step. */
export function phoneError(phone: string): string | null {
    const digits = phone.replace(/[ -]/g, '');
    const valid = /^\d{8}$/.test(digits) && !/^(\d)\1{7}$/.test(digits) && !['12345678', '87654321'].includes(digits);
    return valid ? null : 'Enter a real phone number, such as 8812 3456.';
}
