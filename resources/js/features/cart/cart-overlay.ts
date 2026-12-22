import { ref } from 'vue';

export const overlayHeaders = { 'X-Store-Overlay': '1' };

// Module state: the header cart can remount between an add request and its response.
export const justAdded = ref(false);
let timer: number | undefined;

export function acknowledgeAdd(added: boolean) {
    window.clearTimeout(timer);
    justAdded.value = added;
    if (added) timer = window.setTimeout(() => (justAdded.value = false), 1000);
}
