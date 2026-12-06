/* The docs site's one plugin for docsify.
 *
 * Every page under docs/ is plain Markdown with frontmatter, so that GitHub and any editor show it
 * as it is. This plugin makes docsify show the same pages the way GitHub shows a README:
 *   - frontmatter is removed before rendering, and its title and status become a small header line;
 *   - GitHub alerts (> [!NOTE], [!TIP], [!IMPORTANT], [!WARNING], [!CAUTION]) render as on GitHub;
 *   - images and <picture> sources written relative to the page resolve relative to the page;
 *   - ```mermaid blocks become diagrams that follow the light or dark scheme;
 *   - a poster image linked to a film (<a href="x.mp4"><img></a>) plays the film in place on the site,
 *     while GitHub shows the poster as a link to the file;
 *   - every page ends with a link to edit it on GitHub.
 */
(function () {
  var REPO = 'https://github.com/drksci/conky';
  var BRANCH = 'main';
  var ALERTS = {
    NOTE: ['Note', 'M0 8a8 8 0 1 1 16 0A8 8 0 0 1 0 8Zm8-6.5a6.5 6.5 0 1 0 0 13 6.5 6.5 0 0 0 0-13ZM6.5 7.75A.75.75 0 0 1 7.25 7h1a.75.75 0 0 1 .75.75v2.75h.25a.75.75 0 0 1 0 1.5h-2a.75.75 0 0 1 0-1.5h.25v-2h-.25a.75.75 0 0 1-.75-.75ZM8 6a1 1 0 1 1 0-2 1 1 0 0 1 0 2Z'],
    TIP: ['Tip', 'M8 1.5c-2.363 0-4 1.69-4 3.75 0 .984.424 1.625.984 2.304l.214.253c.223.264.47.556.673.848.284.411.537.896.621 1.49a.75.75 0 0 1-1.484.211c-.04-.282-.163-.547-.37-.847a8.456 8.456 0 0 0-.542-.68c-.084-.1-.173-.205-.268-.32C3.201 7.75 2.5 6.766 2.5 5.25 2.5 2.31 4.863 0 8 0s5.5 2.31 5.5 5.25c0 1.516-.701 2.5-1.328 3.259-.095.115-.184.22-.268.319-.207.245-.383.453-.541.681-.208.3-.33.565-.37.847a.751.751 0 0 1-1.485-.212c.084-.593.337-1.078.621-1.489.203-.292.45-.584.673-.848.075-.088.147-.173.213-.253.561-.679.985-1.32.985-2.304 0-2.06-1.637-3.75-4-3.75ZM5.75 12h4.5a.75.75 0 0 1 0 1.5h-4.5a.75.75 0 0 1 0-1.5ZM6 15.25a.75.75 0 0 1 .75-.75h2.5a.75.75 0 0 1 0 1.5h-2.5a.75.75 0 0 1-.75-.75Z'],
    IMPORTANT: ['Important', 'M0 1.75C0 .784.784 0 1.75 0h12.5C15.216 0 16 .784 16 1.75v9.5A1.75 1.75 0 0 1 14.25 13H8.06l-2.573 2.573A1.458 1.458 0 0 1 3 14.543V13H1.75A1.75 1.75 0 0 1 0 11.25Zm1.75-.25a.25.25 0 0 0-.25.25v9.5c0 .138.112.25.25.25h2a.75.75 0 0 1 .75.75v2.19l2.72-2.72a.749.749 0 0 1 .53-.22h6.5a.25.25 0 0 0 .25-.25v-9.5a.25.25 0 0 0-.25-.25Zm7 2.25v2.5a.75.75 0 0 1-1.5 0v-2.5a.75.75 0 0 1 1.5 0ZM9 9a1 1 0 1 1-2 0 1 1 0 0 1 2 0Z'],
    WARNING: ['Warning', 'M6.457 1.047c.659-1.234 2.427-1.234 3.086 0l6.082 11.378A1.75 1.75 0 0 1 14.082 15H1.918a1.75 1.75 0 0 1-1.543-2.575Zm1.763.707a.25.25 0 0 0-.44 0L1.698 13.132a.25.25 0 0 0 .22.368h12.164a.25.25 0 0 0 .22-.368Zm.53 3.996v2.5a.75.75 0 0 1-1.5 0v-2.5a.75.75 0 0 1 1.5 0ZM9 11a1 1 0 1 1-2 0 1 1 0 0 1 2 0Z'],
    CAUTION: ['Caution', 'M4.47.22A.749.749 0 0 1 5 0h6c.199 0 .389.079.53.22l4.25 4.25c.141.14.22.331.22.53v6a.749.749 0 0 1-.22.53l-4.25 4.25A.749.749 0 0 1 11 16H5a.749.749 0 0 1-.53-.22L.22 11.53A.749.749 0 0 1 0 11V5c0-.199.079-.389.22-.53Zm.84 1.28L1.5 5.31v5.38l3.81 3.81h5.38l3.81-3.81V5.31L10.69 1.5ZM8 4a.75.75 0 0 1 .75.75v3.5a.75.75 0 0 1-1.5 0v-3.5A.75.75 0 0 1 8 4Zm0 8a1 1 0 1 1 0-2 1 1 0 0 1 0 2Z'],
  };
  var FRONT = /^---\n([\s\S]*?)\n---\n/;

  function field(yaml, key) {
    var m = yaml.match(new RegExp('^' + key + ':\\s*(.+)$', 'm'));
    return m ? m[1].replace(/^["']|["']$/g, '').trim() : '';
  }

  function dark() {
    return window.matchMedia && window.matchMedia('(prefers-color-scheme: dark)').matches;
  }

  window.conkyPlugin = function (hook, vm) {
    var meta = {};

    // The header bar of a GitHub repository page: mark, name, a docs pill, and a link to the repo.
    hook.mounted(function () {
      if (document.querySelector('.site-header')) return;
      var h = document.createElement('header');
      h.className = 'site-header';
      h.innerHTML =
        '<a class="site-name" href="#/"><img src="assets/conky-mark.png" alt="" width="28" height="28">' +
        '<span class="site-owner">drksci</span><span class="site-slash">/</span><strong>conky</strong>' +
        '<span class="site-pill">docs</span></a>' +
        '<nav class="site-links">' +
        '<a href="#/guide/start">Get started</a><a href="#/primitives/">Primitives</a><a href="#/examples/">Examples</a>' +
        '<a href="#/reference/cli">Reference</a>' +
        '<a class="site-repo" href="' + REPO + '" target="_blank" rel="noopener" aria-label="conky on GitHub">' +
        '<svg viewBox="0 0 16 16" width="16" height="16" aria-hidden="true"><path d="M8 0c4.42 0 8 3.58 8 8a8.013 8.013 0 0 1-5.45 7.59c-.4.08-.55-.17-.55-.38 0-.27.01-1.13.01-2.2 0-.75-.25-1.23-.54-1.48 1.78-.2 3.65-.88 3.65-3.95 0-.88-.31-1.59-.82-2.15.08-.2.36-1.02-.08-2.12 0 0-.67-.22-2.2.82-.64-.18-1.32-.27-2-.27-.68 0-1.36.09-2 .27-1.53-1.03-2.2-.82-2.2-.82-.44 1.1-.16 1.92-.08 2.12-.51.56-.82 1.28-.82 2.15 0 3.06 1.86 3.75 3.64 3.95-.23.2-.44.55-.51 1.07-.46.21-1.61.55-2.33-.66-.15-.24-.6-.83-1.23-.82-.67.01-.27.38.01.53.34.19.73.9.82 1.13.16.45.68 1.31 2.69.94 0 .67.01 1.3.01 1.49 0 .21-.15.45-.55.37A7.995 7.995 0 0 1 0 8c0-4.42 3.58-8 8-8Z"></path></svg>' +
        '<span>GitHub</span></a></nav>';
      document.body.insertBefore(h, document.body.firstChild);
    });

    hook.beforeEach(function (md) {
      meta = {};
      var m = md.match(FRONT);
      if (m) {
        meta = { kind: field(m[1], 'kind'), status: field(m[1], 'status'), date: field(m[1], 'date') };
        md = md.slice(m[0].length);
      }
      // A Markdown link to a file that is not a page would become a dead route. A link out of
      // docs/ opens on GitHub; a data file inside docs/ (a .csv, a .json) is linked as itself.
      var file = vm.route.file || '';
      var dir = file.indexOf('/') >= 0 ? file.slice(0, file.lastIndexOf('/') + 1) : '';
      var depth = (dir.match(/\//g) || []).length;
      var site = location.origin + location.pathname.replace(/[^/]*$/, '');
      md = md.replace(/(^|[^!])\]\(([^)\s]+)\)/g, function (all, pre, target) {
        if (/^([a-z]+:|#|\/)/i.test(target)) return all;
        var parts = target.split('#');
        var path = parts[0];
        if (!path || /\.md$/.test(path)) return all;
        var ups = (path.match(/\.\.\//g) || []).length;
        var url;
        if (ups > depth) {
          url = REPO + '/blob/' + BRANCH + '/' + new URL(path, 'http://repo.invalid/docs/' + dir).pathname.slice(1);
        } else {
          url = new URL(path, site + dir).href;
        }
        return pre + '](' + url + (parts[1] ? '#' + parts[1] : '') + ')';
      });
      // GitHub alerts: a blockquote whose first line is [!TYPE].
      md = md.replace(/^> \[!(NOTE|TIP|IMPORTANT|WARNING|CAUTION)\]\s*\n((?:>.*(?:\n|$))*)/gm, function (_, type, body) {
        var a = ALERTS[type];
        var text = body.replace(/^> ?/gm, '').trim();
        return '<div class="markdown-alert markdown-alert-' + type.toLowerCase() + '"><p class="markdown-alert-title">' +
          '<svg viewBox="0 0 16 16" width="16" height="16" aria-hidden="true"><path d="' + a[1] + '"></path></svg>' + a[0] +
          '</p>\n\n' + text + '\n\n</div>\n';
      });
      return md;
    });

    hook.afterEach(function (html, next) {
      var file = vm.route.file || '';
      var crumbs = [];
      if (meta.kind && meta.kind !== 'docs-index') crumbs.push('<span class="Label">' + meta.kind + '</span>');
      if (meta.status && meta.status !== 'current') crumbs.push('<span class="Label Label--attention">' + meta.status + '</span>');
      if (meta.date) crumbs.push('<span class="page-date">' + meta.date + '</span>');
      var head = crumbs.length && meta.kind !== 'docs-index' ? '<div class="page-meta">' + crumbs.join('') + '</div>' : '';
      var edit = file ? '<div class="page-edit"><a href="' + REPO + '/blob/' + BRANCH + '/docs/' + file +
        '" target="_blank" rel="noopener">Edit this page on GitHub</a></div>' : '';
      next(head + html + edit);
    });

    hook.doneEach(function () {
      var file = vm.route.file || '';
      var dir = file.indexOf('/') >= 0 ? file.slice(0, file.lastIndexOf('/') + 1) : '';
      var base = new URL(dir, location.origin + location.pathname.replace(/[^/]*$/, ''));
      var section = document.querySelector('.markdown-section');
      if (!section) return;
      section.classList.add('markdown-body');
      // Links docsify did not route (raw HTML <a href="x.md">, or a path outside docs/):
      // a page becomes a site route, and anything outside docs/ opens on GitHub.
      var depth = (dir.match(/\//g) || []).length;
      section.querySelectorAll('a[href]').forEach(function (a) {
        var raw = a.getAttribute('href');
        if (/^([a-z]+:|#|\/)/i.test(raw)) return;
        var parts = raw.split('#');
        var frag = parts[1];
        if ((parts[0].match(/\.\.\//g) || []).length > depth) {
          var inRepo = new URL(parts[0], 'http://repo.invalid/docs/' + dir).pathname.slice(1);
          a.href = REPO + '/blob/' + BRANCH + '/' + inRepo + (frag ? '#' + frag : '');
          a.target = '_blank';
          a.rel = 'noopener';
          return;
        }
        var rel = new URL(parts[0], 'http://docs.invalid/' + dir).pathname.slice(1);
        if (!/\.md$/.test(rel)) return;
        var route = rel.replace(/(^|\/)README\.md$/, '$1').replace(/\.md$/, '');
        a.setAttribute('href', '#/' + route + (frag ? '?id=' + frag : ''));
      });
      // Page-relative images and <picture> sources.
      section.querySelectorAll('img[src], source[srcset]').forEach(function (el) {
        var attr = el.hasAttribute('srcset') ? 'srcset' : 'src';
        var raw = el.getAttribute('data-raw-' + attr) || el.getAttribute(attr);
        if (/^([a-z]+:|\/|#|data:)/i.test(raw)) return;
        el.setAttribute('data-raw-' + attr, raw);
        el.setAttribute(attr, new URL(raw, base).href);
      });
      // A poster linked to a film becomes a player, with the poster as its first frame.
      section.querySelectorAll('a[href$=".mp4"]').forEach(function (a) {
        var img = a.querySelector('img');
        if (!img) return;
        var v = document.createElement('video');
        v.controls = true;
        v.preload = 'none';
        v.playsInline = true;
        v.poster = img.src;
        v.src = new URL(a.getAttribute('href'), base).href;
        v.setAttribute('aria-label', img.alt);
        v.textContent = 'This browser cannot play the film. ';
        v.appendChild(a.cloneNode(true));
        v.style.width = '100%';
        v.style.height = 'auto';
        a.replaceWith(v);
      });
      // Mermaid.
      if (window.mermaid) {
        var blocks = section.querySelectorAll('pre[data-lang="mermaid"]');
        blocks.forEach(function (pre) {
          var div = document.createElement('div');
          div.className = 'mermaid';
          var code = pre.querySelector('code');
          div.textContent = (code || pre).textContent;
          pre.replaceWith(div);
        });
        if (blocks.length) {
          window.mermaid.initialize({ startOnLoad: false, theme: dark() ? 'dark' : 'neutral', fontFamily: 'inherit' });
          window.mermaid.run({ nodes: section.querySelectorAll('.mermaid') });
        }
      }
      // Tables scroll on narrow screens instead of widening the page.
      section.querySelectorAll('table').forEach(function (t) {
        if (t.parentElement.classList.contains('table-wrap')) return;
        var w = document.createElement('div');
        w.className = 'table-wrap';
        t.parentNode.insertBefore(w, t);
        w.appendChild(t);
      });
    });
  };
})();
