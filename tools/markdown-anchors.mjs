// Parse headings and links together. No HTML is rendered.
import { readFileSync } from 'node:fs';
import MarkdownIt from 'markdown-it';

const markdown = new MarkdownIt({ html: true });
// Collect local file URLs so the checker can reject them.
const safeLink = markdown.validateLink;
markdown.validateLink = href => /^file:/i.test(href) || safeLink(href);

for (const rule of markdown.inline.ruler.__rules__) {
  const parse = rule.fn;
  rule.fn = (state, silent) => {
    const start = state.tokens.length;
    const offset = state.src.slice(0, state.pos).split('\n').length - 1;
    const matched = parse(state, silent);
    if (matched && !silent) {
      for (let i = start; i < state.tokens.length; i++) {
        const meta = state.tokens[i].meta;
        state.tokens[i].meta = { ...meta, offset: meta?.offset ?? offset };
      }
    }
    return matched;
  };
}

// Check each definition once, including definitions with no references.
markdown.core.ruler.before('strip_references', 'collect_links', ({ src, tokens, env }) => {
  const seen = new Set();
  const lines = src.split('\n');
  for (const token of tokens) {
    if (token.type !== 'reference_definition') continue;
    const { label } = token.meta;
    let { href } = env.references[label];
    if (seen.has(label)) {
      const duplicate = {};
      markdown.block.parse(lines.slice(token.map[0], token.map[1]).join('\n'), markdown, duplicate, []);
      href = duplicate.references?.[label]?.href ?? href;
    }
    seen.add(label);
    env.links.push([token.map[0] + 1, href]);
  }
});

function documentInfo(text) {
  const links = [];
  const headings = [];
  const html = [];
  const tokens = markdown.parse(text, { links });
  let base = 1;
  for (const [index, token] of tokens.entries()) {
    if (token.map) base = token.map[0] + 1;
    if (token.type === 'heading_open') {
      const heading = tokens[index + 1].children
        .filter(({ type }) => type === 'text' || type === 'code_inline')
        .map(({ content }) => content).join('');
      headings.push(heading);
    }
    if (token.type === 'html_block') html.push([base, token.content]);
    for (const child of token.children ?? []) {
      const line = base + (child.meta?.offset ?? 0);
      if (child.type === 'html_inline') html.push([line, child.content]);
      if (child.meta?.label) continue;
      if (child.type === 'link_open') links.push([line, child.attrGet('href')]);
      if (child.type === 'image') links.push([line, child.attrGet('src')]);
    }
  }
  return { headings, html, links };
}

const documents = JSON.parse(readFileSync(0, 'utf8'));
const results = Object.fromEntries(Object.entries(documents)
  .map(([name, text]) => [name, documentInfo(text)]));
process.stdout.write(JSON.stringify(results));
