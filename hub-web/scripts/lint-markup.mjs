#!/usr/bin/env node
// cas-52b5: accessible names and structure, held over the markup Commander builds.
//
// Two kinds of source are read as syntax trees, so comments are never violations:
//   - HTML held in a string or template literal (`${…}` is a hole), parsed as a fragment;
//   - a control built with createElement and setAttribute, read per block by variable.
// Seven rules, from docs/audits/2026-12-05-commander-modern-web.md, "Fixes by mechanism" 4:
//   label-in-name    a control's aria-label contains the text it shows and no decorative glyph (WCAG 2.5.3)
//   label-needs-role aria-label or aria-labelledby only on an element that can be named
//   title-only       a sentence-long title is also in the name, a description or the page
//   region           a section is not named into a region landmark with aria-label
//   heading          one page h1, no skipped level, a dialog starts at h2, no fake heading
//   repeated-name    a control built once per item must say which item
//   state-in-name    a pressed or expanded control carries no state word, and a pressed one keeps one name
//   table-header     a table has header cells
//   alt-text         an image is not described by its file name
import ts from 'typescript';
import { JSDOM } from 'jsdom';
import { readdirSync, readFileSync } from 'node:fs';
import { relative, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const HOLE = '\uFFFC';
const src = fileURLToPath(new URL('../src', import.meta.url));

/**
 * Deliberate exceptions: the exact count of `rule` allowed in `file`. A count that
 * differs either way fails, so a fixed site cannot leave room for a new one.
 */
export const EXCEPTIONS = [
  { file: 'conversation-list.ts', rule: 'label-needs-role', count: 1, reason: 'project card row; the card rebuild owns it (audit: Project card rows)' },
  { file: 'conversation-list.ts', rule: 'title-only', count: 1, reason: 'project card row; the card rebuild owns it (audit: Project card rows)' },
  { file: 'conversation-list.ts', rule: 'repeated-name', count: 3, reason: 'project card row actions; the card rebuild owns them (audit: Project card rows)' },
  { file: 'project-navigation.ts', rule: 'label-needs-role', count: 1, reason: 'project card badge; the card rebuild owns it (audit: Project card rows)' },
  { file: 'image-viewer.ts', rule: 'alt-text', count: 1, reason: 'the artifact carries only its name; a markdown caption already arrives as that name (reply-images.ts)' },
  { file: 'rich-media.ts', rule: 'alt-text', count: 1, reason: 'the artifact carries only its name; a markdown caption already arrives as that name (reply-images.ts)' },
  { file: 'main.ts', rule: 'region', count: 1, reason: 'Saved messages is a landmark the operator is taken to by name' },
  { file: 'team-view.ts', rule: 'region', count: 1, reason: 'Needs you is a landmark the operator jumps to by name' },
  { file: 'paired-machines.ts', rule: 'repeated-name', count: 1, reason: 'one Remove per paired machine, inside that machine\'s own headed section; not in the sweep list' },
];

const document = new JSDOM('').window.document;

const norm = (text) => text.replaceAll(HOLE, ' ').toLowerCase().normalize('NFKD').replace(/[^\p{L}\p{N}]+/gu, ' ').trim();
const words = (text) => ` ${norm(text)} `;
const contains = (haystack, needle) => words(haystack).includes(words(needle));
const STATE_WORD = /\b(pressed|expanded|collapsed|checked|unchecked|selected|on|off)\b/i;
const CONTROL_ROLES = new Set(['button', 'link', 'tab', 'menuitem', 'menuitemradio', 'menuitemcheckbox', 'checkbox', 'radio', 'switch', 'option', 'treeitem']);
// Elements and roles that ARIA gives no name to: aria-label on them is ignored or read instead of the text.
const UNNAMEABLE_TAGS = new Set(['div', 'span', 'p', 'b', 'i', 'em', 'strong', 'small', 'code', 'time', 'mark', 'u', 's', 'pre', 'label']);
const UNNAMEABLE_ROLES = new Set(['none', 'presentation', 'generic', 'paragraph']);
const STATE_ATTRIBUTES = ['aria-pressed', 'aria-expanded', 'aria-checked', 'aria-selected'];
// Arrows, guillemets and crosses drawn as text: a screen reader speaks each one.
const GLYPH = /[\u00ab\u00bb\u00d7\u2039\u203a\u2190-\u21ff\u2715\u2713]/u;
// A title this long is an explanation or an instruction, not a tooltip for a name.
const SENTENCE_WORDS = 4;
// Data attributes that tie a control to one row of many.
const ITEM_KEY = /^data-(?:machine|account|task|session|device|worker|release|project|row|item|index|id|key)(?:-|$)/;

const roleOf = (el) => el.getAttribute('role')?.trim().split(/\s+/)[0];
const isControl = (el) => {
  const role = roleOf(el);
  if (role) return CONTROL_ROLES.has(role);
  return el.localName === 'button' || el.localName === 'summary' || (el.localName === 'a' && el.hasAttribute('href'));
};
const hiddenFromReaders = (el) => el.matches('[aria-hidden="true"], [hidden], svg, script, style, template');
const hiddenFromSight = (el) => hiddenFromReaders(el) || el.matches('.sr-only, .visually-hidden');

function textOf(el, hidden) {
  let out = '';
  for (const node of el.childNodes) {
    if (node.nodeType === 3) out += node.data;
    else if (node.nodeType === 1 && !hidden(node)) out += ` ${textOf(node, hidden)} `;
  }
  return out;
}
const visibleText = (el) => textOf(el, hiddenFromSight);

/** The spoken name of a control, as far as markup alone can say: its label, else the text it reads (screen-reader-only text included). */
const nameOf = (el) => el.getAttribute('aria-label') ?? textOf(el, hiddenFromReaders);

/** Every shown word of `shown` must sit in `label`, in the words it was written in. */
function labelMissing(label, shown) {
  if (!norm(label) || label.includes(HOLE)) return undefined; // a hole may be the shown word
  return shown.split(HOLE).map(norm).filter(Boolean).find(chunk => !contains(label, chunk));
}

/** Rules over one parsed fragment. `looped` marks markup built once per item. */
function lintFragment(root, { looped, line, shell }) {
  const found = [];
  const add = (rule, el, message) => found.push({ rule, line, message: `${message} (<${el.localName}${el.id ? `#${el.id}` : ''}>)` });
  const all = [...root.querySelectorAll('*')];
  for (const el of all) {
    const label = el.getAttribute('aria-label');
    const named = label !== null || el.hasAttribute('aria-labelledby');
    const role = roleOf(el);
    if (named && UNNAMEABLE_TAGS.has(el.localName) && (!role || UNNAMEABLE_ROLES.has(role))) add('label-needs-role', el, 'aria-label on an element with no role that can be named');
    if (el.localName === 'section' && label !== null && !role) add('region', el, 'aria-label turns a section into a region landmark; the heading already names it');
    if (isControl(el) && label !== null) {
      const missing = labelMissing(label, visibleText(el));
      if (missing) add('label-in-name', el, `aria-label "${label}" lacks the visible text "${missing.trim()}"`);
      else if (GLYPH.test(label)) add('label-in-name', el, `aria-label "${label}" speaks a decorative glyph; hide the glyph and let the text name the control`);
    }
    const title = el.getAttribute('title');
    const spoken = nameOf(el);
    if (title !== null && el.localName !== 'iframe' && norm(title).split(' ').length >= SENTENCE_WORDS && !spoken.includes(HOLE)
      && !el.hasAttribute('aria-description') && !el.hasAttribute('aria-describedby') && !contains(spoken, title)) {
      add('title-only', el, `title "${title}" is shown to a mouse only; say it in text or aria-description`);
    }
    if (STATE_ATTRIBUTES.some(name => el.hasAttribute(name)) && isControl(el) && STATE_WORD.test(norm(nameOf(el)))) {
      add('state-in-name', el, `the name "${nameOf(el).trim()}" repeats a state the control already exposes`);
    }
    // A control that carries an item's id in a data attribute is one of many, wherever its markup was built.
    const perItem = looped || [...el.attributes].some(attribute => ITEM_KEY.test(attribute.name) && attribute.value.includes(HOLE));
    if (perItem && isControl(el) && !el.hasAttribute('aria-labelledby') && !el.hasAttribute('aria-describedby')) {
      const name = nameOf(el);
      if (norm(name) && !name.includes(HOLE)) add('repeated-name', el, `"${name.trim()}" is built once per item and names none of them`);
    }
    if (el.localName === 'h1' && !shell) add('heading', el, 'a second page heading; only the conversation shell owns the h1');
    if (el.localName === 'table' && !el.querySelector('th')) add('table-header', el, 'a table without header cells reads as a bare grid');
  }
  const headings = all.filter(el => /^h[1-6]$/.test(el.localName));
  headings.forEach((heading, index) => {
    const level = Number(heading.localName[1]);
    const before = headings[index - 1];
    if (before && level > Number(before.localName[1]) + 1) add('heading', heading, `skips from h${before.localName[1]} to h${level}`);
  });
  const dialog = all.find(el => el.localName === 'dialog' || roleOf(el) === 'dialog');
  if (dialog) {
    const first = headings.find(heading => dialog.contains(heading));
    if (first && first.localName !== 'h2') add('heading', first, 'a dialog is titled by an h2; the page owns the h1');
  }
  for (const el of all) {
    if (el.localName !== 'header') continue;
    const lead = el.firstElementChild;
    if (lead && (lead.localName === 'strong' || lead.localName === 'b') && el.querySelector('h1, h2, h3, h4, h5, h6') === null) add('heading', lead, 'a title set in bold is not a heading');
  }
  return found;
}

const isLooped = (node) => {
  for (let at = node.parent; at; at = at.parent) {
    if (ts.isForOfStatement(at) || ts.isForInStatement(at) || ts.isForStatement(at) || ts.isWhileStatement(at)) return true;
    if (ts.isFunctionLike(at) && ts.isCallExpression(at.parent) && ts.isPropertyAccessExpression(at.parent.expression) && ['map', 'forEach', 'flatMap'].includes(at.parent.expression.name.text)) return true;
  }
  return false;
};

const stringOf = (node) => {
  if (!node) return undefined;
  if (ts.isStringLiteral(node) || ts.isNoSubstitutionTemplateLiteral(node)) return node.text;
  if (ts.isTemplateExpression(node)) return node.head.text + node.templateSpans.map(span => HOLE + span.literal.text).join('');
  if (ts.isParenthesizedExpression(node)) return stringOf(node.expression);
  return undefined;
};

/** What a block of createElement code says about one element, read from its statements. */
const enclosingFunction = (node) => {
  let at = node.parent;
  while (at && !ts.isFunctionLike(at)) at = at.parent;
  return at;
};

function elementFacts(tag, node) {
  return { tag, node, fn: enclosingFunction(node), text: undefined, label: undefined, labelDynamic: false, textDynamic: false, className: '', readsMore: false, role: undefined, state: new Set(), title: undefined, looped: isLooped(node) };
}

const createdTag = (expression) => {
  if (!expression || !ts.isCallExpression(expression)) return undefined;
  const callee = expression.expression;
  const name = ts.isPropertyAccessExpression(callee) ? callee.name.text : ts.isIdentifier(callee) ? callee.text : '';
  if (name !== 'createElement') return undefined;
  return stringOf(expression.arguments[0])?.toLowerCase();
};

const FILE_NAME = /(?:^|\.)(?:file|attachment|image|entry)\.name$/;

function lintBuilt(file, sf) {
  const found = [];
  // A module-level string constant is a literal: `setAttribute("aria-label", NAME)` names the control once.
  const constants = new Map();
  for (const node of sf.statements) {
    if (!ts.isVariableStatement(node) || !(node.declarationList.flags & ts.NodeFlags.Const)) continue;
    for (const declaration of node.declarationList.declarations) {
      const text = ts.isIdentifier(declaration.name) ? stringOf(declaration.initializer) : undefined;
      if (text !== undefined) constants.set(declaration.name.text, text);
    }
  }
  const literalOf = (node) => stringOf(node) ?? (node && ts.isIdentifier(node) ? constants.get(node.text) : undefined);
  const finish = (facts) => {
    const at = sf.getLineAndCharacterOfPosition(facts.node.getStart(sf)).line + 1;
    const add = (rule, message) => found.push({ rule, line: at, message: `${message} (<${facts.tag}>)` });
    const known = facts.tag !== '?';
    const role = facts.role;
    const control = role ? CONTROL_ROLES.has(role) : !known || facts.tag === 'button' || facts.tag === 'summary' || facts.tag === 'a';
    const named = facts.label !== undefined || facts.labelDynamic;
    if (known && named) {
      if (UNNAMEABLE_TAGS.has(facts.tag) && (!role || UNNAMEABLE_ROLES.has(role))) add('label-needs-role', 'aria-label on an element with no role that can be named');
      if (facts.tag === 'section' && !role) add('region', 'aria-label turns a section into a region landmark; the heading already names it');
    }
    if (known && control && facts.label !== undefined && facts.text !== undefined) {
      const missing = labelMissing(facts.label, facts.text);
      if (missing) add('label-in-name', `aria-label "${facts.label}" lacks the visible text "${missing.trim()}"`);
    }
    if (facts.title !== undefined && facts.tag !== 'iframe' && norm(facts.title).split(' ').length >= SENTENCE_WORDS && !facts.describes && !contains(`${facts.label ?? ''} ${facts.text ?? ''}`, facts.title)) {
      add('title-only', `title "${facts.title}" is shown to a mouse only; say it in text or aria-description`);
    }
    if (control && facts.state.size) {
      const spoken = `${facts.label ?? ''} ${facts.text ?? ''}`;
      if (STATE_WORD.test(norm(spoken))) add('state-in-name', `the name "${spoken.trim()}" repeats a state the control already exposes`);
      else if (facts.state.has('aria-pressed') && (facts.labelDynamic || facts.textDynamic)) add('state-in-name', 'the name changes with the pressed state; keep one name, or drop aria-pressed');
    }
    // One element per item, built in a loop, with a name that is the same for every item.
    if (facts.looped && known && !facts.labelledBy && !facts.describes && !facts.readsMore) {
      const name = facts.label ?? (control ? facts.text : undefined);
      if (name !== undefined && norm(name) && !name.includes(HOLE)) add('repeated-name', `"${name.trim()}" is built once per item and names none of them`);
    }
    if (facts.tag === 'h1') add('heading', 'a second page heading; only the conversation shell owns the h1');
    if (facts.altFrom) add('alt-text', `alt text "${facts.altFrom}" is a file name; prefer the caption the supervisor wrote`);
  };

  function block(statements, outer) {
    const scope = new Map(outer);
    const mine = [];
    const factsFor = (name, node) => {
      let facts = scope.get(name);
      if (!facts) { facts = elementFacts('?', node); scope.set(name, facts); mine.push(facts); }
      return facts;
    };
    const declare = (name, expression, node) => {
      const tag = createdTag(expression);
      if (tag) { const facts = elementFacts(tag, node); scope.set(name, facts); mine.push(facts); }
      else scope.delete(name);
    };
    const statement = (node) => {
      if (ts.isVariableStatement(node)) {
        for (const declaration of node.declarationList.declarations) {
          if (ts.isIdentifier(declaration.name)) declare(declaration.name.text, declaration.initializer, declaration);
          if (declaration.initializer) walk(declaration.initializer);
        }
        return;
      }
      if (ts.isExpressionStatement(node)) {
        const expression = node.expression;
        if (ts.isBinaryExpression(expression) && expression.operatorToken.kind === ts.SyntaxKind.EqualsToken) {
          const target = expression.left;
          if (ts.isIdentifier(target)) declare(target.text, expression.right, expression);
          else if (ts.isPropertyAccessExpression(target) && ts.isIdentifier(target.expression)) {
            const property = target.name.text;
            const value = stringOf(expression.right);
            if (property === 'alt' && FILE_NAME.test(expression.right.getText(sf))) factsFor(target.expression.text, node).altFrom = expression.right.getText(sf);
            const facts = scope.get(target.expression.text);
            // Text given where the control is built is its name; text given later, in a handler, is a state it passes through.
            if (facts && property === 'textContent' && enclosingFunction(node) === facts.fn) {
              if (value !== undefined) facts.text = value;
              else if (ts.isConditionalExpression(expression.right)) facts.textDynamic = true;
            }
            if (facts && property === 'title' && value !== undefined) facts.title = value;
            if (facts && property === 'role' && value !== undefined) facts.role = value;
            if (facts && property === 'className' && value !== undefined) facts.className = value;
          }
        } else if (ts.isCallExpression(expression) && ts.isPropertyAccessExpression(expression.expression) && ts.isIdentifier(expression.expression.expression)) {
          const call = expression.expression.name.text;
          const name = stringOf(expression.arguments[0]);
          const value = expression.arguments[1];
          // Screen-reader-only text appended to a control is part of its spoken name.
          const parent = scope.get(expression.expression.expression.text);
          if (parent && (call === 'append' || call === 'appendChild')) {
            for (const argument of expression.arguments) if (ts.isIdentifier(argument) && /\bsr-only\b/.test(scope.get(argument.text)?.className ?? '')) parent.readsMore = true;
          }
          if (call === 'setAttribute' && name) {
            const track = name === 'aria-label' || name === 'aria-labelledby' || name === 'role' || name === 'title' || name === 'aria-description' || name === 'aria-describedby' || STATE_ATTRIBUTES.includes(name);
            const facts = track ? factsFor(expression.expression.expression.text, node) : undefined;
            if (facts) {
              if (name === 'aria-label') {
                const literal = literalOf(value);
                if (literal !== undefined) facts.label = literal; else facts.labelDynamic = true;
              }
              if (name === 'aria-labelledby') facts.labelledBy = true;
              if (name === 'aria-description' || name === 'aria-describedby') facts.describes = true;
              if (name === 'role') facts.role = stringOf(value);
              if (STATE_ATTRIBUTES.includes(name)) facts.state.add(name);
              if (name === 'title' && stringOf(value) !== undefined) facts.title = stringOf(value);
            }
          }
        }
      }
      walk(node);
    };
    const walk = (node) => {
      ts.forEachChild(node, child => {
        if (ts.isBlock(child) || ts.isCaseClause(child) || ts.isDefaultClause(child)) block(child.statements, scope);
        else walk(child);
      });
    };
    for (const node of statements) statement(node);
    mine.forEach(finish);
  }
  block(sf.statements, new Map());
  return found.map(violation => ({ file, ...violation }));
}

/** Every violation in one TypeScript source, as `{ file, line, rule, message }`. */
export function lintSource(text, file = 'source.ts') {
  const sf = ts.createSourceFile(file, text, ts.ScriptTarget.Latest, true);
  const found = [];
  const visit = (node) => {
    const value = stringOf(node);
    if (value !== undefined && /<[a-z][\w-]*[\s>/]/i.test(value) && value.includes('>')) {
      const template = document.createElement('template');
      // A hole straight inside a thead is the header row, which the parser would throw out of the table.
      template.innerHTML = value.replace(/(<thead[^>]*>)\s*\uFFFC/gi, '$1<tr><th>\uFFFC</th></tr>');
      const line = sf.getLineAndCharacterOfPosition(node.getStart(sf)).line + 1;
      for (const violation of lintFragment(template.content, { looped: isLooped(node), line, shell: /(?:^|\/)conversation-shell\.ts$/.test(file) })) found.push({ file, ...violation });
    }
    ts.forEachChild(node, visit);
  };
  visit(sf);
  for (const violation of lintBuilt(file, sf)) found.push(violation);
  return found;
}

function sourceFiles(dir) {
  return readdirSync(dir, { withFileTypes: true }).flatMap(entry => {
    const path = resolve(dir, entry.name);
    if (entry.isDirectory()) return sourceFiles(path);
    return /\.ts$/.test(entry.name) && !/\.(test|d)\.ts$/.test(entry.name) ? [path] : [];
  });
}

/** Violations in the tree that no exception covers, plus any exception whose count has drifted. */
export function checkTree(dir = src, exceptions = EXCEPTIONS) {
  const violations = sourceFiles(dir).flatMap(path => lintSource(readFileSync(path, 'utf8'), relative(dir, path)));
  const errors = [];
  const key = (file, rule) => `${file}\0${rule}`;
  const allowed = new Map(exceptions.map(entry => [key(entry.file, entry.rule), entry]));
  const seen = new Map();
  for (const violation of violations) {
    const entry = allowed.get(key(violation.file, violation.rule));
    if (entry) { seen.set(entry, [...(seen.get(entry) ?? []), violation]); continue; }
    errors.push(`${violation.file}:${violation.line}: ${violation.rule}: ${violation.message}`);
  }
  for (const entry of exceptions) {
    const count = seen.get(entry)?.length ?? 0;
    if (count !== entry.count) errors.push(`${entry.file}: ${entry.rule}: ${count} found, exception allows ${entry.count} (${entry.reason}); update the exception`);
  }
  return errors;
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const errors = checkTree();
  if (errors.length) {
    console.error(errors.join('\n'));
    process.exitCode = 1;
  } else console.log('lint-markup: PASS (names, regions, headings and titles hold over every markup string)');
}
