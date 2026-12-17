use std::cmp::{max, min};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fmt::Write;

use css_definition_syntax::generate::{self, GenerateOptions};
use css_definition_syntax::parser::{CombinatorType, Multiplier, Node, Type, parse};
use css_definition_syntax::walk::{WalkOptions, walk};
use css_syntax_types::{CssValuesItem, SpecLink};
#[cfg(not(test))]
use rari_deps::webref_css::css_ref_data;
use serde::Serialize;

use crate::error::SyntaxError;
use crate::syntax_provider::SyntaxProvider;

#[cfg(test)]
fn css_ref_data() -> &'static css_syntax_types::WebrefCss {
    static DATA: std::sync::OnceLock<&'static css_syntax_types::WebrefCss> =
        std::sync::OnceLock::new();
    DATA.get_or_init(|| {
        let directory = tempfile::tempdir().expect("failed to create test data directory");
        rari_types::globals::DATA_DIR
            .set(directory.path().to_path_buf())
            .expect("test data directory must be initialized before loading CSS data");
        rari_deps::webref_css::update_webref_css(directory.path())
            .expect("failed to initialize test CSS data");
        // The loader retains the parsed data after the temporary directory is removed.
        rari_deps::webref_css::css_ref_data()
    })
}

pub type ItemAndHref = (&'static CssValuesItem, Option<&'static SpecLink>);

#[derive(Default, Serialize, Debug)]
pub struct Flattened {
    pub values: BTreeMap<&'static str, ItemAndHref>,
    pub functions: BTreeMap<&'static str, ItemAndHref>,
    pub types: BTreeMap<&'static str, ItemAndHref>,
}

pub enum ItemType {
    Property,
    AtRule,
}

#[derive(Debug, Clone, Copy)]
pub enum CssType<'a> {
    Property(&'a str),
    AtRule(&'a str),
    AtRuleDescriptor(&'a str, &'a str),
    Function(&'a str),
    Type(&'a str),
    ShorthandProperty(&'a str),
}

fn scope_chain(scope: Option<&str>) -> Vec<&str> {
    scope.into_iter().chain(["__global_scope__"]).collect()
}

/// Get the formal syntax for a property from the webref data.
/// The optional scope refers to the syntax scope with a `for` key in the webref data.
/// If the scoped value cannot be found, an unscoped fallback is tried. The `extractor`
/// is a closure that extracts the relevant subtree syntax from the webref data.
fn get_generic_syntax<T: SyntaxProvider + 'static + std::fmt::Debug>(
    name: &str,
    scope: Option<&str>,
    field: &'static BTreeMap<String, BTreeMap<String, T>>,
) -> Syntax {
    let scopes = scope_chain(scope);
    for scope in scopes {
        if let Some(scoped) = field.get(scope)
            && let Some(item) = scoped.get(name)
        {
            let mut specs = BTreeSet::new();

            // Add the main spec link if present
            if let Some(spec_link) = item.spec_link().as_ref() {
                specs.insert(spec_link);
            }

            // Add extended spec links
            specs.extend(item.extended_spec_links().iter());

            return Syntax {
                syntax: item.syntax().clone().unwrap_or_default(),
                specs: if specs.is_empty() {
                    None
                } else {
                    Some(specs.into_iter().collect())
                },
            };
        }
    }
    Syntax::default()
}

/// Get the formal syntax for an at-rule descriptor from the webref data.
pub fn get_at_rule_descriptor_syntax(
    at_rule_descriptor_name: &str,
    at_rule_name: &str,
    scope: Option<&str>,
) -> Syntax {
    let scopes = scope_chain(scope);
    for scope in scopes {
        if let Some(scoped) = css_ref_data().atrules.get(scope)
            && let Some(at_rule) = scoped.get(at_rule_name)
            && let Some(at_rule_descriptor) = at_rule.descriptors.get(at_rule_descriptor_name)
        {
            return Syntax {
                syntax: at_rule_descriptor.syntax.clone().unwrap_or_default(),
                specs: at_rule_descriptor.spec_link.as_ref().map(|s| vec![s]),
            };
        }
    }

    Syntax::default()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyntaxLine {
    pub name: String,
    pub syntax: String,
    pub specs: Option<Vec<&'static SpecLink>>,
    /// `Some` only for constituent expansions; the top-level heading is the
    /// current page.
    pub heading_url: Option<String>,
}

impl SyntaxLine {
    fn parse(&self) -> Result<Node, SyntaxError> {
        parse(&self.syntax).map_err(|source| SyntaxError::ParseError {
            name: self.name.clone(),
            syntax: self.syntax.clone(),
            source,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Syntax {
    pub syntax: String,
    pub specs: Option<Vec<&'static SpecLink>>,
}

impl Syntax {
    pub fn to_syntax_line(self, name: impl Into<String>) -> SyntaxLine {
        SyntaxLine {
            name: name.into(),
            syntax: self.syntax,
            specs: self.specs,
            heading_url: None,
        }
    }
}

#[inline]
fn should_skip_expansion(name: &str) -> bool {
    name == "color" || name == "gradient"
}

pub fn get_syntax(typ: CssType, scope: Option<&str>) -> SyntaxLine {
    get_syntax_internal(typ, scope, false)
}

fn get_syntax_internal(typ: CssType, scope: Option<&str>, top_level: bool) -> SyntaxLine {
    match typ {
        CssType::ShorthandProperty(name) | CssType::Property(name) => {
            let trimmed = name
                .trim_start_matches(['<', '\''])
                .trim_end_matches(['\'', '>']);
            get_generic_syntax(trimmed, scope, &css_ref_data().properties).to_syntax_line(name)
        }
        CssType::Type(name) => {
            let name = name.trim_end_matches("_value");
            if should_skip_expansion(name) && !top_level {
                Syntax::default().to_syntax_line(format!("<{name}>"))
            } else {
                get_generic_syntax(name, scope, &css_ref_data().types)
                    .to_syntax_line(format!("<{name}>"))
            }
        }
        CssType::Function(name) => {
            let name = format!("{name}()");
            get_generic_syntax(&name, scope, &css_ref_data().functions)
                .to_syntax_line(format!("<{name}>"))
        }
        CssType::AtRule(name) => {
            get_generic_syntax(name, scope, &css_ref_data().atrules).to_syntax_line(name)
        }
        CssType::AtRuleDescriptor(name, at_rule_name) => {
            get_at_rule_descriptor_syntax(name, at_rule_name, scope).to_syntax_line(name)
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LinkedToken {
    Asterisk,
    Plus,
    QuestionMark,
    CurlyBraces,
    HashMark,
    ExclamationPoint,
    Brackets,
    SingleBar,
    DoubleBar,
    DoubleAmpersand,
    Juxtaposition,
}

impl From<CombinatorType> for LinkedToken {
    fn from(value: CombinatorType) -> Self {
        match value {
            CombinatorType::Space => Self::Juxtaposition,
            CombinatorType::DoubleAmpersand => Self::DoubleAmpersand,
            CombinatorType::DoubleVerticalLine => Self::DoubleBar,
            CombinatorType::VerticalLine => Self::SingleBar,
        }
    }
}

impl LinkedToken {
    pub fn fragment(&self) -> &str {
        match self {
            LinkedToken::Asterisk => "asterisk",
            LinkedToken::Plus => "plus",
            LinkedToken::QuestionMark => "question_mark",
            LinkedToken::CurlyBraces => "curly_braces",
            LinkedToken::HashMark => "hash_mark",
            LinkedToken::ExclamationPoint => "exclamation_point_!",
            LinkedToken::Brackets => "brackets",
            LinkedToken::SingleBar => "single_bar",
            LinkedToken::DoubleBar => "double_bar",
            LinkedToken::DoubleAmpersand => "double_ampersand",
            LinkedToken::Juxtaposition => "juxtaposition",
        }
    }
}

#[derive(Debug)]
struct Term {
    pub length: usize,
    pub text: String,
}
/// Which `Web/CSS/Reference/` bucket a formal-syntax node refers to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CssRefKind {
    /// A `<type>` or `<function()>` node.
    Type,
    /// A `<'property'>` node.
    Property,
}

impl CssRefKind {
    fn default_category(self) -> &'static str {
        match self {
            Self::Type => "Values",
            Self::Property => "Properties",
        }
    }
}

/// Callback resolving a CSS type or property to an MDN reference path.
/// If it returns `None` the term should be rendered without a link.
pub type CssRefResolver<'a> = &'a dyn Fn(CssRefKind, &str) -> Option<String>;

/// How to turn formal-syntax references into links.
#[derive(Default, Clone, Copy)]
pub struct RefLinks<'a> {
    pub resolver: Option<CssRefResolver<'a>>,
    /// `Reference/…` sub-path of the page being rendered, so headings
    /// resolving to it aren't linked to themselves.
    pub page_path: Option<&'a str>,
}

pub struct SyntaxRenderer<'a> {
    pub locale_str: &'a str,
    pub value_definition_url: &'a str,
    pub syntax_tooltip: &'a HashMap<LinkedToken, String>,
    pub constituents: HashSet<Node>,
    pub links: RefLinks<'a>,
}

impl SyntaxRenderer<'_> {
    /// Heading URL for a constituent expansion, or `None` if undocumented.
    /// `name` is the rendered heading, e.g. `<rect()>`.
    fn heading_url(&self, kind: CssRefKind, name: &str) -> Option<String> {
        let slug = name
            .strip_prefix('<')
            .and_then(|n| n.strip_suffix('>'))
            .unwrap_or(name);
        let path = self.links.resolver?(kind, slug)?;
        if self
            .links
            .page_path
            .is_some_and(|own| own.eq_ignore_ascii_case(&path))
        {
            return None;
        }
        Some(format!(
            "/{}/docs/Web/CSS/Reference/{path}",
            self.locale_str
        ))
    }

    pub fn render(&self, output: &mut String, syntax: &SyntaxLine) -> Result<(), SyntaxError> {
        let typ = html_escape::encode_safe(&syntax.name);
        match &syntax.heading_url {
            Some(url) => write!(
                output,
                r#"<span class="token property" id="{typ}"><a href="{url}">{typ}</a> = </span><br/>"#
            )?,
            None => write!(
                output,
                r#"<span class="token property" id="{typ}">{typ} = </span><br/>"#
            )?,
        }

        let ast = syntax.parse()?;

        match ast {
            Node::Group(ref group) if group.combinator == CombinatorType::Space => {
                let combinator = group.combinator;
                output.push_str(&self.render_terms(&[ast], combinator)?)
            }
            Node::Group(group) => {
                output.push_str(&self.render_terms(&group.terms, group.combinator)?)
            }
            _ => return Err(SyntaxError::ExpectedGroupNode(ast)),
        };
        Ok(())
    }

    fn generate_linked_token(
        &self,
        out: &mut String,
        linked_token: LinkedToken,
        copy: &str,
        pre_suf: Option<(Option<&str>, Option<&str>)>,
    ) -> Result<(), SyntaxError> {
        let url = &self.value_definition_url;
        let fragment = linked_token.fragment();
        let tooltip = self
            .syntax_tooltip
            .get(&linked_token)
            .map(|s| s.as_str())
            .unwrap_or_default();
        let (prefix, suffix) = match pre_suf {
            Some((pre, suf)) => (pre.unwrap_or_default(), suf.unwrap_or_default()),
            None => ("", ""),
        };
        write!(
            out,
            r#"{prefix}<a href="{url}#{fragment}" title="{tooltip}">{copy}</a>{suffix}"#
        )?;
        Ok(())
    }

    fn render_multiplier(&self, multiplier: &Multiplier) -> Result<String, SyntaxError> {
        let Multiplier {
            comma,
            min,
            max,
            term,
        } = multiplier;
        let mut out = String::new();
        write!(&mut out, "{}", self.render_term(term)?.text)?;
        if *comma {
            self.generate_linked_token(&mut out, LinkedToken::HashMark, "#", None)?
        }
        match (min, max) {
            (0, 0) if *comma => {
                self.generate_linked_token(&mut out, LinkedToken::QuestionMark, "?", None)?
            }
            (0, 0) => self.generate_linked_token(&mut out, LinkedToken::Asterisk, "*", None)?,
            (0, 1) => self.generate_linked_token(&mut out, LinkedToken::QuestionMark, "?", None)?,
            (1, 0) if *comma => (),
            (1, 0) => self.generate_linked_token(&mut out, LinkedToken::Plus, "+", None)?,
            (1, 1) => (),
            _ => {
                let copy = match (min, max) {
                    (min, max) if min == max => format!("{{{min}}}"),
                    (min, 0) => format!("{{{min},}}"),
                    (min, max) => format!("{{{min},{max}}}"),
                };
                self.generate_linked_token(&mut out, LinkedToken::CurlyBraces, &copy, None)?;
            }
        };
        Ok(out)
    }

    fn render_reference(&self, kind: CssRefKind, slug: &str, encoded: &str) -> String {
        // FIXME: this should have the class type but to be compatible we use property
        let span = format!(r#"<span class="token property">{encoded}</span>"#);
        let path = match self.links.resolver {
            Some(resolve) => match resolve(kind, slug) {
                Some(path) => path,
                None => return span,
            },
            None => format!("{}/{slug}", kind.default_category()),
        };
        format!(
            r#"<a href="/{}/docs/Web/CSS/Reference/{path}">{span}</a>"#,
            self.locale_str
        )
    }

    fn render_node(&self, name: &str, node: &Node) -> Result<String, SyntaxError> {
        let out = match node {
            Node::Multiplier(multiplier) => self.render_multiplier(multiplier)?,
            Node::Token(_) if name == ")" => r#"<span class="token function">)</span>"#.into(),
            Node::Property(_) => {
                let encoded = html_escape::encode_safe(name);
                if name.starts_with("<'") && name.ends_with("'>") {
                    let slug = &name[2..name.len() - 2];
                    self.render_reference(CssRefKind::Property, slug, &encoded)
                } else {
                    format!(r#"<span class="token property">{encoded}</span>"#)
                }
            }
            Node::Type(typ) => {
                let encoded = html_escape::encode_safe(name);
                let slug = match name {
                    name if name.starts_with('<') && name.ends_with('>') => {
                        &name[1..name.find(" [").or(name.find('[')).unwrap_or(name.len() - 1)]
                    }
                    name => &name[0..name.find(" [").or(name.find('[')).unwrap_or(name.len())],
                };

                if self.constituents.contains(node)
                    || self.constituents.contains(&Node::Type(Type {
                        name: typ.name.clone(),
                        opts: None,
                    }))
                {
                    // FIXME: this should have the class type but to be compatible we use property
                    format!(r#"<span class="token property">{encoded}</span>"#,)
                } else {
                    self.render_reference(CssRefKind::Type, slug, &encoded)
                }
            }
            Node::Function(_) => {
                let encoded = html_escape::encode_safe(name);
                format!(r#"<span class="token function">{encoded}</span>"#)
            }
            Node::Keyword(_) => {
                let encoded = html_escape::encode_safe(name);
                format!(r#"<span class="token keyword">{encoded}</span>"#)
            }
            Node::Group(group) => {
                let mut opening_bracket_link = String::new();
                self.generate_linked_token(
                    &mut opening_bracket_link,
                    LinkedToken::Brackets,
                    "[",
                    Some((None, Some(" "))),
                )?;
                let mut closing_bracket_link = String::new();
                self.generate_linked_token(
                    &mut closing_bracket_link,
                    LinkedToken::Brackets,
                    "]",
                    Some((Some(" "), None)),
                )?;

                let mut out = name
                    .replace("[ ", &opening_bracket_link)
                    .replace(" ]", &closing_bracket_link);
                // TODO: remove
                if group.combinator != CombinatorType::Space {
                    let mut combinator_link = String::new();
                    self.generate_linked_token(
                        &mut combinator_link,
                        group.combinator.into(),
                        group.combinator.as_str_compact(),
                        Some((Some(" "), Some(" "))),
                    )?;
                    out = out.replace(group.combinator.as_str(), &combinator_link);
                }
                out
            }
            _ => name.to_string(),
        };
        Ok(out)
    }

    fn render_term(&self, term: &Node) -> Result<Term, SyntaxError> {
        let length = generate::generate(term, Default::default())?
            .chars()
            .count();
        let text = generate::generate(
            term,
            GenerateOptions {
                decorate: &|name, node| self.render_node(&name, node).unwrap_or(name),
                ..Default::default()
            },
        )?;
        Ok(Term { length, text })
    }

    fn render_terms(
        &self,
        terms: &[Node],
        combinator: CombinatorType,
    ) -> Result<String, SyntaxError> {
        let terms = terms
            .iter()
            .map(|node| self.render_term(node))
            .collect::<Result<Vec<_>, SyntaxError>>()?;

        let max_line_len = 50;
        let max_term_len = min(
            terms.iter().map(|i| i.length).max().unwrap_or_default(),
            max_line_len,
        ) as i32;

        let len = terms.len();
        terms.into_iter().enumerate().try_fold(
            String::new(),
            |mut output, (i, Term { text, length })| {
                let space_count = max(2, max_term_len + 2 - length as i32);
                let combinator_text = if combinator == CombinatorType::Space {
                    "".to_string()
                } else if i < len - 1 {
                    let linked_token = LinkedToken::from(combinator);
                    format!(
                        r#"<a href="{}#{}" title="{}">{}</a>"#,
                        self.value_definition_url,
                        linked_token.fragment(),
                        self.syntax_tooltip
                            .get(&linked_token)
                            .map(|s| s.as_str())
                            .unwrap_or_default(),
                        combinator.as_str_compact()
                    )
                } else {
                    Default::default()
                };
                write!(
                    output,
                    "  {text}{}{combinator_text}<br/>",
                    " ".repeat(space_count as usize)
                )
                .map_err(|_| SyntaxError::IoError)?;

                Ok::<String, SyntaxError>(output)
            },
        )
    }

    fn get_constituent_syntaxes(
        &mut self,
        syntax: SyntaxLine,
    ) -> Result<Vec<SyntaxLine>, SyntaxError> {
        let mut all_constituents = vec![];

        let mut last_len: usize;
        let mut last_syntax_len = 0;

        let mut constituent_syntaxes: Vec<SyntaxLine> = vec![syntax];

        loop {
            last_len = all_constituents.len();
            get_nodes_for_syntaxes(
                &constituent_syntaxes[last_syntax_len..],
                &mut all_constituents,
            )?;

            if all_constituents.len() <= last_len {
                break;
            }

            last_syntax_len = constituent_syntaxes.len();

            for constituent in all_constituents[last_len..].iter_mut() {
                if let Some(constituent_entry) = match &mut constituent.node {
                    Node::Type(typ) if typ.name.ends_with("()") => {
                        let mut syntax =
                            get_syntax(CssType::Function(&typ.name[..typ.name.len() - 2]), None);
                        syntax.heading_url = self.heading_url(CssRefKind::Type, &syntax.name);
                        Some(syntax)
                    }
                    Node::Type(typ) => {
                        let mut syntax = get_syntax(CssType::Type(&typ.name), None);
                        typ.opts = None;
                        syntax.heading_url = self.heading_url(CssRefKind::Type, &syntax.name);
                        Some(syntax)
                    }
                    Node::Property(property) => {
                        let mut syntax = get_syntax(CssType::Property(&property.name), None);
                        syntax.name = format!("<{}>", syntax.name);
                        syntax.heading_url =
                            self.heading_url(CssRefKind::Property, &property.name);
                        Some(syntax)
                    }
                    // Node::Function(function) => Some(get_syntax(CssType::Function(&function.name))),
                    // No `heading_url`: the only at-keyword a page reaches is its
                    // own, which dedupes against the top-level line.
                    Node::AtKeyword(at_keyword) => {
                        Some(get_syntax(CssType::AtRule(&at_keyword.name), None))
                    }
                    _ => None,
                } && !constituent_entry.syntax.is_empty()
                    // Ignore `heading_url`, so a type reached as both `<x>` and
                    // `<'x'>` still collapses to one expansion.
                    && !constituent_syntaxes.iter().any(|s| {
                        s.name == constituent_entry.name
                            && s.syntax == constituent_entry.syntax
                            && s.specs == constituent_entry.specs
                    })
                {
                    constituent.syntax_used = true;
                    constituent_syntaxes.push(constituent_entry)
                }
            }
        }
        self.constituents
            .extend(all_constituents.into_iter().filter_map(|constituent| {
                if constituent.syntax_used {
                    Some(constituent.node)
                } else {
                    None
                }
            }));
        Ok(constituent_syntaxes)
    }
}

#[derive(Debug)]
struct Constituent {
    node: Node,
    syntax_used: bool,
}

impl From<Node> for Constituent {
    fn from(node: Node) -> Self {
        Constituent {
            node,
            syntax_used: false,
        }
    }
}

pub enum SyntaxInput<'a> {
    SyntaxString(&'a str),
    Css(CssType<'a>),
}

fn scope_from_browser_compat(browser_compat: Option<&str>) -> Option<&str> {
    browser_compat.and_then(|entry| entry.split('.').nth(2))
}

fn get_syntax_for_browser_compat(typ: CssType<'_>, browser_compat: Option<&str>) -> SyntaxLine {
    get_syntax_internal(typ, scope_from_browser_compat(browser_compat), true)
}

/// Whether any entry resolves to a different top-level syntax or specs than the first.
/// Constituents are resolved unscoped, so they cannot differ.
pub fn has_distinct_syntaxes(typ: CssType<'_>, browser_compat: &[String]) -> bool {
    let Some((first, rest)) = browser_compat.split_first() else {
        return false;
    };
    let first_scope = scope_from_browser_compat(Some(first));
    let mut other_scopes = rest
        .iter()
        .map(|entry| scope_from_browser_compat(Some(entry)))
        .filter(|scope| *scope != first_scope)
        .peekable();
    if other_scopes.peek().is_none() {
        return false;
    }
    // Specs are compared too, as they are rendered in the sources footer.
    let rendered_parts = |scope| {
        let SyntaxLine { syntax, specs, .. } = get_syntax_internal(typ, scope, true);
        (syntax, specs)
    };
    let first_parts = rendered_parts(first_scope);
    other_scopes.any(|scope| rendered_parts(scope) != first_parts)
}

pub fn render_formal_syntax(
    syntax: SyntaxInput,
    browser_compat: Option<&str>,
    locale_str: &str,
    value_definition_url: &str,
    syntax_tooltip: &HashMap<LinkedToken, String>,
    sources_prefix: Option<&str>,
    links: RefLinks,
) -> Result<String, SyntaxError> {
    let (syntax, skip_first) = match syntax {
        SyntaxInput::SyntaxString(syntax_str) => {
            let (name, syntax, skip_first) =
                if let Some((name, syntax)) = syntax_str.split_once("=") {
                    (name, syntax.trim().to_string(), false)
                } else {
                    ("dummy", syntax_str.into(), true)
                };
            (
                SyntaxLine {
                    name: name.trim().to_string(),
                    syntax,
                    specs: None,
                    heading_url: None,
                },
                skip_first,
            )
        }
        SyntaxInput::Css(css) => {
            let syntax = get_syntax_for_browser_compat(css, browser_compat);
            if syntax.syntax.is_empty() {
                return Err(SyntaxError::NoSyntaxFound);
            }
            (syntax, false)
        }
    };

    render_formal_syntax_internal(
        syntax,
        locale_str,
        value_definition_url,
        syntax_tooltip,
        sources_prefix,
        skip_first,
        links,
    )
}

fn render_formal_syntax_internal(
    syntax: SyntaxLine,
    locale_str: &str,
    value_definition_url: &str,
    syntax_tooltip: &'_ HashMap<LinkedToken, String>,
    sources_prefix: Option<&str>,
    skip_first: bool,
    links: RefLinks,
) -> Result<String, SyntaxError> {
    let mut renderer = SyntaxRenderer {
        locale_str,
        value_definition_url,
        syntax_tooltip,
        constituents: Default::default(),
        links,
    };
    let mut out = String::new();
    write!(out, r#"<pre class="notranslate css-formal-syntax">"#)?;
    let mut constituents = renderer.get_constituent_syntaxes(syntax)?;

    for (i, constituent) in constituents
        .iter()
        .skip(if skip_first { 1 } else { 0 })
        .enumerate()
    {
        if i > 0 {
            out.push_str("<br/>");
        }
        renderer.render(&mut out, constituent)?;
    }

    let specs = constituents.iter_mut().fold(vec![], |mut acc, s| {
        if let Some(specs_vec) = s.specs.take() {
            for spec in specs_vec {
                if !acc.contains(&spec) {
                    acc.push(spec);
                }
            }
        }
        acc
    });

    out.push_str("</pre>");
    if !specs.is_empty() {
        out.push_str("<footer>");
        let mut spec_links = BTreeSet::new();

        for spec in specs.iter() {
            let mut url_without_fragment = spec.url.clone();
            url_without_fragment.set_fragment(None);
            spec_links.insert(SpecLink {
                url: url_without_fragment,
                title: spec.title.clone(),
            });
        }

        if let Some(sources_prefix) = sources_prefix {
            // The sources_prefix l10n value has a replacement for the spec links, denoted by `{ $specs }`.
            // Replace this placeholder by the comma-separated list of specs
            out.push_str(
                &sources_prefix.replace(
                    "{ $specs }",
                    spec_links
                        .iter()
                        .map(|spec| {
                            format!(r#"<a href="{}">{}</a>"#, spec.url.as_str(), spec.title)
                        })
                        .collect::<Vec<String>>()
                        .join(", ")
                        .as_str(),
                ),
            );
        }
        out.push_str("</footer>");
    }
    Ok(out)
}

fn get_nodes_for_syntaxes(
    syntaxes: &[SyntaxLine],
    constituents: &mut Vec<Constituent>,
) -> Result<(), SyntaxError> {
    for syntax in syntaxes {
        if syntax.syntax.is_empty() {
            continue;
        }
        let ast = syntax.parse()?;

        walk(
            &ast,
            &WalkOptions::<Vec<Constituent>> {
                enter: |node: &Node, context: &mut Vec<Constituent>| {
                    if !should_skip_expansion(node.str_name())
                        && !context.iter().any(|constituent| constituent.node == *node)
                    {
                        context.push(node.clone().into())
                    }
                    Ok(())
                },
                ..Default::default()
            },
            constituents,
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod test {
    use std::sync::LazyLock;

    use super::*;

    static TOOLTIPS: LazyLock<HashMap<LinkedToken, String>> = LazyLock::new(|| {
        [(LinkedToken::Asterisk, "Asterisk: the entity may occur zero, one or several times".to_string()),
    (LinkedToken::Plus, "Plus: the entity may occur one or several times".to_string()),
    (LinkedToken::QuestionMark, "Question mark: the entity is optional".to_string()),
    (LinkedToken::CurlyBraces, "Curly braces: encloses two integers defining the minimal and maximal numbers of occurrences of the entity, or a single integer defining the exact number required".to_string()),
    (LinkedToken::HashMark, "Hash mark: the entity is repeated one or several times, each occurrence separated by a comma".to_string()),
    (LinkedToken::ExclamationPoint,"Exclamation point: the group must produce at least one value".to_string()),
    (LinkedToken::Brackets, "Brackets: enclose several entities, combinators, and multipliers to transform them as a single component".to_string()),
    (LinkedToken::SingleBar, "Single bar: exactly one of the entities must be present".to_string()),
    (LinkedToken::DoubleBar, "Double bar: one or several of the entities must be present, in any order".to_string()),
    (LinkedToken::DoubleAmpersand, "Double ampersand: all of the entities must be present, in any order".to_string())].into_iter().collect()
    });

    #[test]
    fn test_get_syntax_color_property_color() {
        let SyntaxLine { name, syntax, .. } =
            get_syntax_internal(CssType::Property("color"), None, true);
        assert_eq!(name, "color");
        assert_eq!(syntax, "<color>");
    }
    #[test]
    fn test_get_syntax_color_property_content_visibility() {
        let SyntaxLine { name, syntax, .. } =
            get_syntax(CssType::Property("content-visibility"), None);
        assert_eq!(name, "content-visibility");
        assert_eq!(syntax, "visible | auto | hidden");
    }
    #[test]
    fn test_get_syntax_length_type() {
        let SyntaxLine { name, syntax, .. } = get_syntax(CssType::Type("length"), None);
        assert_eq!(name, "<length>");
        assert_eq!(syntax, "");
    }
    #[test]
    fn test_get_syntax_color_type() {
        let SyntaxLine { name, syntax, .. } =
            get_syntax_internal(CssType::Type("color_value"), None, true);
        assert_eq!(name, "<color>");
        assert_eq!(
            syntax,
            "<color-base> | currentColor | <system-color> | <contrast-color()> | <device-cmyk()> | <light-dark-color>"
        );
    }
    #[test]
    fn test_get_syntax_minmax_function() {
        let SyntaxLine { name, syntax, .. } =
            get_syntax(CssType::Function("minmax"), Some("grid-template-columns"));
        assert_eq!(name, "<minmax()>");
        assert_eq!(syntax, "minmax(min, max)");
    }
    #[test]
    fn test_get_syntax_sin_function() {
        let SyntaxLine { name, syntax, .. } = get_syntax(CssType::Function("sin"), None);
        assert_eq!(name, "<sin()>");
        assert_eq!(syntax, "sin( <calc-sum> )");
    }
    #[test]
    fn test_get_syntax_media_at_rule() {
        let SyntaxLine { name, syntax, .. } = get_syntax(CssType::AtRule("@media"), None);
        assert_eq!(name, "@media");
        assert_eq!(syntax, "@media <media-query-list> { <rule-list> }");
    }
    #[test]
    fn test_get_syntax_padding_property() {
        let SyntaxLine { name, syntax, .. } = get_syntax(CssType::Property("padding"), None);
        assert_eq!(name, "padding");
        assert_eq!(syntax, "<'padding-top'>{1,4}");
    }
    #[test]
    fn test_get_syntax_gradient_type() {
        let SyntaxLine { name, syntax, .. } =
            get_syntax_internal(CssType::Type("gradient"), None, true);
        assert_eq!(name, "<gradient>");
        assert_eq!(
            syntax,
            "[ <linear-gradient()> | <repeating-linear-gradient()> | <radial-gradient()> | <repeating-radial-gradient()> | <conic-gradient()> | <repeating-conic-gradient()> | <2d-gradient> ]"
        );
    }

    #[test]
    fn test_get_atrule_descriptor_counter_style_additive_symbols() {
        let SyntaxLine { name, syntax, .. } = get_syntax(
            CssType::AtRuleDescriptor("additive-symbols", "@counter-style"),
            None,
        );
        assert_eq!(name, "additive-symbols");
        assert_eq!(syntax, "[ <integer [0,∞]> && <symbol> ]#");
    }

    #[test]
    fn test_render_terms() -> Result<(), SyntaxError> {
        // Stand-in for the page index: only these constituents have a page.
        let resolver = |kind: CssRefKind, slug: &str| -> Option<String> {
            assert_eq!(kind, CssRefKind::Type);
            match slug {
                "system-color" => Some("Values/system-color".into()),
                "contrast-color()" => Some("Values/color_value/contrast-color".into()),
                "device-cmyk()" => Some("Values/color_value/device-cmyk".into()),
                _ => None,
            }
        };
        let renderer = SyntaxRenderer {
            locale_str: "en-US",
            value_definition_url: "/en-US/docs/Web/CSS/Guides/Values_and_units/Value_definition_syntax",
            syntax_tooltip: &TOOLTIPS,
            constituents: Default::default(),
            links: RefLinks {
                resolver: Some(&resolver),
                ..Default::default()
            },
        };
        let SyntaxLine {
            name: _, syntax, ..
        } = get_syntax_internal(CssType::Type("color_value"), None, true);
        if let Node::Group(group) = parse(&syntax)? {
            let rendered = renderer.render_terms(&group.terms, group.combinator)?;
            assert_eq!(
                rendered,
                "  <span class=\"token property\">&lt;color-base&gt;</span>        <a href=\"/en-US/docs/Web/CSS/Guides/Values_and_units/Value_definition_syntax#single_bar\" title=\"Single bar: exactly one of the entities must be present\">|</a><br/>  <span class=\"token keyword\">currentColor</span>        <a href=\"/en-US/docs/Web/CSS/Guides/Values_and_units/Value_definition_syntax#single_bar\" title=\"Single bar: exactly one of the entities must be present\">|</a><br/>  <a href=\"/en-US/docs/Web/CSS/Reference/Values/system-color\"><span class=\"token property\">&lt;system-color&gt;</span></a>      <a href=\"/en-US/docs/Web/CSS/Guides/Values_and_units/Value_definition_syntax#single_bar\" title=\"Single bar: exactly one of the entities must be present\">|</a><br/>  <a href=\"/en-US/docs/Web/CSS/Reference/Values/color_value/contrast-color\"><span class=\"token property\">&lt;contrast-color()&gt;</span></a>  <a href=\"/en-US/docs/Web/CSS/Guides/Values_and_units/Value_definition_syntax#single_bar\" title=\"Single bar: exactly one of the entities must be present\">|</a><br/>  <a href=\"/en-US/docs/Web/CSS/Reference/Values/color_value/device-cmyk\"><span class=\"token property\">&lt;device-cmyk()&gt;</span></a>     <a href=\"/en-US/docs/Web/CSS/Guides/Values_and_units/Value_definition_syntax#single_bar\" title=\"Single bar: exactly one of the entities must be present\">|</a><br/>  <span class=\"token property\">&lt;light-dark-color&gt;</span>  <br/>"
            );
        } else {
            panic!("no group node")
        }
        Ok(())
    }

    #[test]
    fn test_render_node() -> Result<(), SyntaxError> {
        let expected = "<pre class=\"notranslate css-formal-syntax\"><span class=\"token property\" id=\"padding\">padding = </span><br/>  <a href=\"/en-US/docs/Web/CSS/Reference/Properties/padding-top\"><span class=\"token property\">&lt;&#x27;padding-top&#x27;&gt;</span></a><a href=\"/en-US/docs/Web/CSS/Guides/Values_and_units/Value_definition_syntax#curly_braces\" title=\"Curly braces: encloses two integers defining the minimal and maximal numbers of occurrences of the entity, or a single integer defining the exact number required\">{1,4}</a>  <br/><br/><span class=\"token property\" id=\"&lt;padding-top&gt;\">&lt;padding-top&gt; = </span><br/>  <span class=\"token property\">&lt;length-percentage [0,∞]&gt;</span>  <br/><br/><span class=\"token property\" id=\"&lt;length-percentage&gt;\">&lt;length-percentage&gt; = </span><br/>  <a href=\"/en-US/docs/Web/CSS/Reference/Values/length\"><span class=\"token property\">&lt;length&gt;</span></a>      <a href=\"/en-US/docs/Web/CSS/Guides/Values_and_units/Value_definition_syntax#single_bar\" title=\"Single bar: exactly one of the entities must be present\">|</a><br/>  <a href=\"/en-US/docs/Web/CSS/Reference/Values/percentage\"><span class=\"token property\">&lt;percentage&gt;</span></a>  <br/></pre><footer></footer>";
        let result = render_formal_syntax(
            SyntaxInput::Css(CssType::Property("padding")),
            None,
            "en-US",
            "/en-US/docs/Web/CSS/Guides/Values_and_units/Value_definition_syntax",
            &TOOLTIPS,
            None,
            Default::default(),
        )?;
        assert_eq!(result, expected);
        Ok(())
    }

    #[test]
    fn test_render_function() -> Result<(), SyntaxError> {
        let expected = "<pre class=\"notranslate css-formal-syntax\"><span class=\"token property\" id=\"&lt;hue-rotate()&gt;\">&lt;hue-rotate()&gt; = </span><br/>  <span class=\"token function\">hue-rotate(</span> <a href=\"/en-US/docs/Web/CSS/Guides/Values_and_units/Value_definition_syntax#brackets\" title=\"Brackets: enclose several entities, combinators, and multipliers to transform them as a single component\">[</a> <a href=\"/en-US/docs/Web/CSS/Reference/Values/angle\"><span class=\"token property\">&lt;angle&gt;</span></a> <a href=\"/en-US/docs/Web/CSS/Guides/Values_and_units/Value_definition_syntax#single_bar\" title=\"Single bar: exactly one of the entities must be present\">|</a> <a href=\"/en-US/docs/Web/CSS/Reference/Values/zero\"><span class=\"token property\">&lt;zero&gt;</span></a> <a href=\"/en-US/docs/Web/CSS/Guides/Values_and_units/Value_definition_syntax#brackets\" title=\"Brackets: enclose several entities, combinators, and multipliers to transform them as a single component\">]</a><a href=\"/en-US/docs/Web/CSS/Guides/Values_and_units/Value_definition_syntax#question_mark\" title=\"Question mark: the entity is optional\">?</a> <span class=\"token function\">)</span>  <br/></pre><footer></footer>";
        let result = render_formal_syntax(
            SyntaxInput::Css(CssType::Function("hue-rotate")),
            Some("css.types.filter-function.hue-rotate"),
            "en-US",
            "/en-US/docs/Web/CSS/Guides/Values_and_units/Value_definition_syntax",
            &TOOLTIPS,
            None,
            Default::default(),
        )?;
        assert_eq!(result, expected);
        Ok(())
    }

    #[test]
    fn test_render_parse_error_names_syntax() {
        let result = render_formal_syntax(
            SyntaxInput::SyntaxString("<foo> = <length>{1, 4}"),
            None,
            "en-US",
            "/en-US/docs/Web/CSS/Guides/Values_and_units/Value_definition_syntax",
            &TOOLTIPS,
            None,
            Default::default(),
        );
        assert_eq!(
            result.map_err(|e| e.to_string()),
            Err(
                "Failed to parse syntax of <foo> (`<length>{1, 4}`): Parse error: Expected number"
                    .to_string()
            )
        );
    }

    /// `<angle>` is documented, `<zero>` is not.
    #[test]
    fn test_render_type_with_resolver() -> Result<(), SyntaxError> {
        let resolver = |kind: CssRefKind, slug: &str| match (kind, slug) {
            (CssRefKind::Type, "angle") => Some("Values/angle".to_string()),
            _ => None,
        };
        let result = render_formal_syntax(
            SyntaxInput::Css(CssType::Function("hue-rotate")),
            Some("css.types.filter-function.hue-rotate"),
            "en-US",
            "/en-US/docs/Web/CSS/Guides/Values_and_units/Value_definition_syntax",
            &TOOLTIPS,
            None,
            RefLinks {
                resolver: Some(&resolver),
                ..Default::default()
            },
        )?;
        assert!(
            result.contains(
                r#"<a href="/en-US/docs/Web/CSS/Reference/Values/angle"><span class="token property">&lt;angle&gt;</span></a>"#
            ),
            "resolved type should be linked: {result}"
        );
        assert!(
            result.contains(r#"<span class="token property">&lt;zero&gt;</span>"#),
            "unresolved type should still render as a token: {result}"
        );
        assert!(
            !result.contains("Reference/Values/zero"),
            "unresolved type should not be linked: {result}"
        );
        Ok(())
    }

    /// Same for the `<'property'>` branch.
    #[test]
    fn test_render_property_with_resolver() -> Result<(), SyntaxError> {
        let unresolvable = |_: CssRefKind, _: &str| None;
        let result = render_formal_syntax(
            SyntaxInput::Css(CssType::Property("padding")),
            None,
            "en-US",
            "/en-US/docs/Web/CSS/Guides/Values_and_units/Value_definition_syntax",
            &TOOLTIPS,
            None,
            RefLinks {
                resolver: Some(&unresolvable),
                ..Default::default()
            },
        )?;
        assert!(
            result
                .contains(r#"<span class="token property">&lt;&#x27;padding-top&#x27;&gt;</span>"#),
            "unresolved property should still render as a token: {result}"
        );
        assert!(
            !result.contains("Reference/Properties/padding-top"),
            "unresolved property should not be linked: {result}"
        );
        Ok(())
    }

    /// `<'padding-top'>` is documented, `<length-percentage>` is not.
    #[test]
    fn test_render_constituent_heading_with_resolver() -> Result<(), SyntaxError> {
        let resolver = |kind: CssRefKind, slug: &str| match (kind, slug) {
            (CssRefKind::Property, "padding-top") => Some("Properties/padding-top".to_string()),
            _ => None,
        };
        let result = render_formal_syntax(
            SyntaxInput::Css(CssType::Property("padding")),
            None,
            "en-US",
            "/en-US/docs/Web/CSS/Guides/Values_and_units/Value_definition_syntax",
            &TOOLTIPS,
            None,
            RefLinks {
                resolver: Some(&resolver),
                ..Default::default()
            },
        )?;
        assert!(
            result.contains(
                r#"<span class="token property" id="&lt;padding-top&gt;"><a href="/en-US/docs/Web/CSS/Reference/Properties/padding-top">&lt;padding-top&gt;</a> = </span>"#
            ),
            "resolved expansion heading should be linked: {result}"
        );
        assert!(
            result.contains(
                r#"<span class="token property" id="&lt;length-percentage&gt;">&lt;length-percentage&gt; = </span>"#
            ),
            "unresolved expansion heading should stay plain: {result}"
        );
        assert!(
            result.contains(r#"<span class="token property" id="padding">padding = </span>"#),
            "top-level heading should not be linked: {result}"
        );
        Ok(())
    }

    #[test]
    fn test_render_function_scoped() -> Result<(), SyntaxError> {
        // rect() from the clip specs
        let expected = "<pre class=\"notranslate css-formal-syntax\"><span class=\"token property\" id=\"&lt;rect()&gt;\">&lt;rect()&gt; = </span><br/>  <span class=\"token function\">rect(</span> <a href=\"/en-US/docs/Web/CSS/Reference/Values/top\"><span class=\"token property\">&lt;top&gt;</span></a> , <a href=\"/en-US/docs/Web/CSS/Reference/Values/right\"><span class=\"token property\">&lt;right&gt;</span></a> , <a href=\"/en-US/docs/Web/CSS/Reference/Values/bottom\"><span class=\"token property\">&lt;bottom&gt;</span></a> , <a href=\"/en-US/docs/Web/CSS/Reference/Values/left\"><span class=\"token property\">&lt;left&gt;</span></a> <span class=\"token function\">)</span>  <br/></pre><footer></footer>";
        let result = render_formal_syntax(
            SyntaxInput::Css(CssType::Function("rect")),
            Some("css.properties.clip"),
            "en-US",
            "/en-US/docs/Web/CSS/Guides/Values_and_units/Value_definition_syntax",
            &TOOLTIPS,
            None,
            Default::default(),
        )?;
        assert_eq!(result, expected);

        // rect() from the shape specs
        let expected = "<pre class=\"notranslate css-formal-syntax\"><span class=\"token property\" id=\"&lt;rect()&gt;\">&lt;rect()&gt; = </span><br/>  <span class=\"token function\">rect(</span> <a href=\"/en-US/docs/Web/CSS/Guides/Values_and_units/Value_definition_syntax#brackets\" title=\"Brackets: enclose several entities, combinators, and multipliers to transform them as a single component\">[</a> <span class=\"token property\">&lt;length-percentage&gt;</span> <a href=\"/en-US/docs/Web/CSS/Guides/Values_and_units/Value_definition_syntax#single_bar\" title=\"Single bar: exactly one of the entities must be present\">|</a> <span class=\"token keyword\">auto</span> <a href=\"/en-US/docs/Web/CSS/Guides/Values_and_units/Value_definition_syntax#brackets\" title=\"Brackets: enclose several entities, combinators, and multipliers to transform them as a single component\">]</a><a href=\"/en-US/docs/Web/CSS/Guides/Values_and_units/Value_definition_syntax#curly_braces\" title=\"Curly braces: encloses two integers defining the minimal and maximal numbers of occurrences of the entity, or a single integer defining the exact number required\">{4}</a> <a href=\"/en-US/docs/Web/CSS/Guides/Values_and_units/Value_definition_syntax#brackets\" title=\"Brackets: enclose several entities, combinators, and multipliers to transform them as a single component\">[</a> <span class=\"token keyword\">round</span> <a href=\"/en-US/docs/Web/CSS/Reference/Properties/border-radius\"><span class=\"token property\">&lt;&#x27;border-radius&#x27;&gt;</span></a> <a href=\"/en-US/docs/Web/CSS/Guides/Values_and_units/Value_definition_syntax#brackets\" title=\"Brackets: enclose several entities, combinators, and multipliers to transform them as a single component\">]</a><a href=\"/en-US/docs/Web/CSS/Guides/Values_and_units/Value_definition_syntax#question_mark\" title=\"Question mark: the entity is optional\">?</a> <span class=\"token function\">)</span>  <br/><br/><span class=\"token property\" id=\"&lt;length-percentage&gt;\">&lt;length-percentage&gt; = </span><br/>  <a href=\"/en-US/docs/Web/CSS/Reference/Values/length\"><span class=\"token property\">&lt;length&gt;</span></a>      <a href=\"/en-US/docs/Web/CSS/Guides/Values_and_units/Value_definition_syntax#single_bar\" title=\"Single bar: exactly one of the entities must be present\">|</a><br/>  <a href=\"/en-US/docs/Web/CSS/Reference/Values/percentage\"><span class=\"token property\">&lt;percentage&gt;</span></a>  <br/><br/><span class=\"token property\" id=\"&lt;border-radius&gt;\">&lt;border-radius&gt; = </span><br/>  <span class=\"token property\">&lt;length-percentage [0,∞]&gt;</span><a href=\"/en-US/docs/Web/CSS/Guides/Values_and_units/Value_definition_syntax#curly_braces\" title=\"Curly braces: encloses two integers defining the minimal and maximal numbers of occurrences of the entity, or a single integer defining the exact number required\">{1,4}</a> <a href=\"/en-US/docs/Web/CSS/Guides/Values_and_units/Value_definition_syntax#brackets\" title=\"Brackets: enclose several entities, combinators, and multipliers to transform them as a single component\">[</a> / <span class=\"token property\">&lt;length-percentage [0,∞]&gt;</span><a href=\"/en-US/docs/Web/CSS/Guides/Values_and_units/Value_definition_syntax#curly_braces\" title=\"Curly braces: encloses two integers defining the minimal and maximal numbers of occurrences of the entity, or a single integer defining the exact number required\">{1,4}</a> <a href=\"/en-US/docs/Web/CSS/Guides/Values_and_units/Value_definition_syntax#brackets\" title=\"Brackets: enclose several entities, combinators, and multipliers to transform them as a single component\">]</a><a href=\"/en-US/docs/Web/CSS/Guides/Values_and_units/Value_definition_syntax#question_mark\" title=\"Question mark: the entity is optional\">?</a>  <br/></pre><footer></footer>";
        let result = render_formal_syntax(
            SyntaxInput::Css(CssType::Function("rect")),
            Some("css.types.basic-shape.rect"),
            "en-US",
            "/en-US/docs/Web/CSS/Guides/Values_and_units/Value_definition_syntax",
            &TOOLTIPS,
            None,
            Default::default(),
        )?;
        assert_eq!(result, expected);

        Ok(())
    }

    #[test]
    fn test_get_scoped_syntax() {
        let result = get_syntax(CssType::Function("rect"), Some("basic-shape"));
        assert_eq!(
            result.syntax,
            "rect( [ <length-percentage> | auto ]{4} [ round <'border-radius'> ]? )"
        );

        let result = get_syntax(CssType::Function("rect"), Some("clip"));
        assert_eq!(result.syntax, "rect( <top>, <right>, <bottom>, <left> )");
    }

    #[test]
    fn test_distinct_browser_compat_syntaxes() {
        struct Case {
            name: &'static str,
            typ: CssType<'static>,
            entries: &'static [&'static str],
            expected_distinct: bool,
        }

        let cases = [
            Case {
                name: "shared display scope",
                typ: CssType::Type("display-inside"),
                entries: &[
                    "css.properties.display.flow-root",
                    "css.properties.display.flex",
                ],
                expected_distinct: false,
            },
            Case {
                name: "global at-rule fallback",
                typ: CssType::AtRule("@scope"),
                entries: &["css.at-rules.scope", "css.selectors.nesting.at-scope"],
                expected_distinct: false,
            },
            Case {
                name: "different function scopes",
                typ: CssType::Function("rect"),
                entries: &["css.types.basic-shape.rect", "css.properties.clip.rect"],
                expected_distinct: true,
            },
            Case {
                name: "different scope after matching entry",
                typ: CssType::Function("rect"),
                entries: &[
                    "css.types.basic-shape.rect",
                    "css.types.basic-shape.rect",
                    "css.properties.clip.rect",
                ],
                expected_distinct: true,
            },
            Case {
                name: "single entry",
                typ: CssType::Function("rect"),
                entries: &["css.properties.clip.rect"],
                expected_distinct: false,
            },
        ];

        for Case {
            name,
            typ,
            entries,
            expected_distinct,
        } in cases
        {
            let entries = entries
                .iter()
                .map(|entry| (*entry).to_string())
                .collect::<Vec<_>>();
            assert_eq!(
                has_distinct_syntaxes(typ, &entries),
                expected_distinct,
                "{name}: {:?}",
                entries
                    .iter()
                    .map(|entry| get_syntax_for_browser_compat(typ, Some(entry)))
                    .collect::<Vec<_>>()
            );
        }
    }

    #[test]
    fn test_get_generic_syntax() {
        let color = get_generic_syntax("color", None, &css_ref_data().properties);
        assert_eq!(color.syntax, "<color>");

        let border = get_generic_syntax("border", None, &css_ref_data().properties);
        assert_eq!(border.syntax, "<line-width> || <line-style> || <color>");

        let grid_template_rows =
            get_generic_syntax("grid-template-rows", None, &css_ref_data().properties);
        assert_eq!(
            grid_template_rows.syntax,
            "none | <track-list> | <auto-track-list> | subgrid <line-name-list>?"
        );
    }

    #[test]
    fn test_render_if_function() -> Result<(), SyntaxError> {
        // Regression test for https://github.com/mdn/rari/issues/668
        // The if() syntax contains `;?` (a literal token followed by an optional
        // multiplier), which previously failed with "Parse error: Unexpected input".
        let result = render_formal_syntax(
            SyntaxInput::Css(CssType::Function("if")),
            Some("css.types.if"),
            "en-US",
            "/en-US/docs/Web/CSS/Guides/Values_and_units/Value_definition_syntax",
            &TOOLTIPS,
            None,
            Default::default(),
        )?;
        assert!(result.contains("&lt;if()&gt;"));
        assert!(result.contains("if-branch"));
        // Question-mark multiplier on `;` must be rendered as a linked token.
        assert!(result.contains("question_mark"));
        Ok(())
    }

    #[test]
    fn test_render_cursor_property() -> Result<(), SyntaxError> {
        // Regression test for https://github.com/mdn/rari/issues/596
        // The cursor-image type syntax uses a stacked multiplier ({2}?) which
        // previously caused a "Parse error: Unexpected input" error.
        let result = render_formal_syntax(
            SyntaxInput::Css(CssType::Property("cursor")),
            Some("css.properties.cursor"),
            "en-US",
            "/en-US/docs/Web/CSS/Guides/Values_and_units/Value_definition_syntax",
            &TOOLTIPS,
            None,
            Default::default(),
        )?;
        assert!(result.contains("cursor-image"));
        assert!(result.contains("cursor-predefined"));
        assert!(result.contains("{2}"));
        Ok(())
    }
}
