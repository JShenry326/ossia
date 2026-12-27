import { parseFragment, serializeOuter } from 'parse5';

// Keep the original page coordinates for the catalog mask and case excerpts.
// Only the interactive viewer needs the invisible hit boxes and ownership data.
export function scorePreview(source) {
  const svg = parseFragment(source).childNodes.find((node) => node.tagName === 'svg');
  const attr = (node, name) => node.attrs?.find((a) => a.name === name)?.value;
  const [, top, width] = attr(svg, 'viewBox').split(/\s+/).map(Number);
  // Cards show 0.61 page widths. Allow extra space for stems and slurs.
  const cutoff = top + width * 0.8;
  const paths = new Map();
  function keep(node) {
    if (node.nodeName === '#text') return !!node.value.trim();
    if (node.tagName === 'rect')
      return attr(node, 'fill') !== 'none' || attr(node, 'stroke') !== 'none';
    if (node.tagName === 'g') {
      const translate = /^translate\([^,]+,\s*([\d.-]+)\)$/.exec(attr(node, 'transform'));
      if (translate && Number(translate[1]) > cutoff) return false;
      node.attrs = node.attrs.filter((a) => !a.name.startsWith('data-ossia-'));
      node.childNodes = node.childNodes.filter(keep);
      return node.childNodes.length > 0;
    }
    // LilyPond repeats the same outlines for noteheads, accidentals and clefs.
    if (node.tagName === 'path' && !attr(node, 'id')) {
      const markup = serializeOuter(node);
      const id = paths.get(markup);
      if (id) {
        node.tagName = 'use';
        node.nodeName = 'use';
        node.attrs = [{ name: 'href', value: '#' + id }];
      } else {
        const key = 'glyph-' + paths.size;
        paths.set(markup, key);
        node.attrs.push({ name: 'id', value: key });
      }
    }
    return true;
  }
  svg.childNodes = svg.childNodes.filter(keep);
  return serializeOuter(svg);
}
