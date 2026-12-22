export interface PanelColors {
    panel: string;
    accent: string;
}

/**
 * A dark and a light shade of the artwork's dominant hue, readable against each other. Colourful pixels count more than grey or black ones,
 * and the fixed lightness keeps the text readable on any result.
 */
export function panelColors(image: HTMLImageElement): PanelColors | null {
    const size = 24;
    const canvas = document.createElement('canvas');
    canvas.width = canvas.height = size;
    const context = canvas.getContext('2d', { willReadFrequently: true });
    if (!context) return null;
    context.drawImage(image, 0, 0, size, size);
    const { data } = context.getImageData(0, 0, size, size);

    const total = [0, 0, 0];
    let weights = 0;
    for (let at = 0; at < data.length; at += 4) {
        const rgb = [data[at], data[at + 1], data[at + 2]];
        const weight = (Math.max(...rgb) - Math.min(...rgb) + 1) * (data[at + 3] / 255);
        rgb.forEach((value, channel) => (total[channel] += value * weight));
        weights += weight;
    }
    if (!weights) return null;

    const [red, green, blue] = total.map((value) => value / weights / 255);
    const max = Math.max(red, green, blue);
    const range = max - Math.min(red, green, blue);
    let hue = 0;
    if (range) {
        if (max === red) hue = (green - blue) / range;
        else if (max === green) hue = (blue - red) / range + 2;
        else hue = (red - green) / range + 4;
    }
    const saturation = max ? Math.min(range / max, 0.6) : 0;
    const tone = `${Math.round((hue * 60 + 360) % 360)} ${Math.round(saturation * 100)}%`;
    return { panel: `hsl(${tone} 17%)`, accent: `hsl(${tone} 78%)` };
}
