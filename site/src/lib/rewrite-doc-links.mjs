// The docs are written for GitHub: they link to each other as `language.md` and
// each opens with its own `# Title`. The site serves the same files, so this
// drops the first heading (the layout prints the title) and turns those links
// into page routes. It also wraps every table so a wide one scrolls instead of
// stretching the page.

const ROUTES = new Map([['README', 'start']]);

const routeFor = (name) => ROUTES.get(name) ?? name.toLowerCase();

const LINK = /^(?:\.\/)?([\w.-]+)\.md(#.*)?$/;

export default {
  name: 'ondine-doc-shape',
  before(_root, ctx) {
    ctx.data.droppedTitle = false;
  },
  element: [
    {
      filter: ['h1'],
      visit(node, ctx) {
        if (ctx.data.droppedTitle) {
          return;
        }
        ctx.data.droppedTitle = true;
        ctx.removeNode(node);
      },
    },
    {
      filter: ['a'],
      visit(node, ctx) {
        const href = node.properties?.href;
        if (typeof href !== 'string') {
          return;
        }
        const match = LINK.exec(href);
        if (match) {
          ctx.setProperty(node, 'href', `../${routeFor(match[1])}/${match[2] ?? ''}`);
        }
      },
    },
    {
      filter: ['table'],
      visit(node, ctx) {
        ctx.wrapNode(node, {
          type: 'element',
          tagName: 'div',
          properties: { className: ['table-wrap'] },
          children: [],
        });
      },
    },
  ],
};
