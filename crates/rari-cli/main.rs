use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::env;
use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::sync::Arc;
use std::sync::mpsc::channel;
use std::thread::spawn;
use std::time::Duration;

use anyhow::{Error, anyhow};
use clap::{Args, Parser, Subcommand};
use clap_verbosity_flag::Verbosity;
use dashmap::DashMap;
use dialoguer::Confirm;
use dialoguer::theme::ColorfulTheme;
use rari_doc::build::{
    build_blog_pages, build_contributor_spotlight_pages, build_curriculum_pages, build_docs,
    build_generic_pages, build_spas, build_top_level_meta,
};
use rari_doc::cached_readers::{
    CACHED_DOC_PAGE_FILES, blog_files, contributor_spotlight_files, curriculum_files,
    generic_content_files, read_and_cache_doc_pages, translated_locale_paths,
};
use rari_doc::issues::IN_MEMORY;
use rari_doc::pages::json::BuiltPage;
use rari_doc::pages::page::Page;
use rari_doc::pages::types::doc::Doc;
use rari_doc::reader::read_docs_parallel;
use rari_doc::search_index::build_search_index;
use rari_doc::templ::templs::TEMPL_MAP;
use rari_doc::utils::{TEMPL_RECORDER_SENDER, TemplStatEvent, locale_and_typ_from_path};
use rari_sitemap::Sitemaps;
use rari_tools::add_redirect::add_redirect;
use rari_tools::fix::fixer::fix_all;
use rari_tools::history::gather_history;
use rari_tools::inventory::gather_inventory;
use rari_tools::r#move::r#move;
use rari_tools::redirects::{fix_redirects, validate_redirects};
use rari_tools::remove::remove;
use rari_tools::sidebars::{fmt_sidebars, sync_sidebars};
use rari_tools::sync_translated_content::sync_translated_content;
use rari_types::globals::{
    SETTINGS, blog_root, build_out_root, content_root, content_translated_root,
    contributor_spotlight_root, curriculum_root, generic_content_root,
};
use rari_types::locale::{Locale, LocaleFilter};
use rari_types::settings::Settings;
use rari_utils::io::read_to_string;
use self_update::cargo_crate_version;
use tabwriter::TabWriter;
use tracing::level_filters::LevelFilter;
use tracing::{Level, info};
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use tracing_subscriber::{Layer, filter};

mod serve;

// musl's allocator takes a global lock, which throttles parallel builds.
#[cfg(target_env = "musl")]
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

#[derive(Parser)]
#[command(version, about, long_about = None)]
#[command(propagate_version = true)]
struct Cli {
    /// Skip updating dependencies (bcd, webref, ...)
    #[arg(short, long, env = "RARI_SKIP_UPDATES")]
    skip_updates: bool,
    /// Force update all dependencies, ignoring cache
    #[arg(long, conflicts_with = "skip_updates")]
    force_updates: bool,
    #[command(flatten)]
    verbose: Verbosity,
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Build MDN.
    Build(BuildArgs),
    /// Run the local dev server.
    Serve(ServeArgs),
    /// Collect the git history.
    GitHistory,
    /// Self-update rari (caution if installed from npm)
    Update(UpdateArgs),
    /// Export json schema.
    ExportSchema(ExportSchemaArgs),
    /// Subcommands for altering content programmatically
    #[command(subcommand)]
    Content(ContentSubcommand),
    Lsp,
}

#[derive(Args)]
struct FixFlawsArgs {
    #[arg(short, long, help = "Only fix flaws for <LOCALE>")]
    locale: Option<Locale>,
    #[arg(long, help = "Fix all content types")]
    all: bool,
    #[arg(long, help = "Fix flaws in content (default if no flags specified)")]
    content: bool,
    #[arg(long, help = "Fix flaws in blog posts")]
    blog: bool,
    #[arg(long, help = "Fix flaws in curriculum pages")]
    curriculum: bool,
    #[arg(long, help = "Fix flaws in contributor spotlights")]
    spotlights: bool,
    #[arg(long, help = "Fix flaws in generic-content pages")]
    generics: bool,
}
#[derive(Args)]
struct ExportSchemaArgs {
    output_file: Option<PathBuf>,
}

#[derive(Subcommand)]
enum ContentSubcommand {
    /// Moves content pages from one slug to another.
    Move(MoveArgs),
    /// Deletes content pages.
    Delete(DeleteArgs),
    /// Adds a redirect from->to pair to the redirect map.
    ///
    /// The locale is inferred from the from_url.
    AddRedirect(AddRedirectArgs),
    /// Syncs translated content for all or a list of locales.
    SyncTranslatedContent(SyncTranslatedContentArgs),
    /// Formats all sidebars.
    FmtSidebars,
    /// Sync sidebars with redirects
    SyncSidebars,
    /// Fixes redirects across all locales.
    ///
    /// This shortens multiple redirect chains to single ones.
    /// This is also run as part of sync_translated_content.
    FixRedirects(FixRedirectArgs),
    /// Validate redirects.
    ValidateRedirects(ValidateRedirectArgs),
    /// Create content inventory as JSON
    Inventory,
    /// Fix all flaws (currently only broken_links)
    FixFlaws(FixFlawsArgs),
}

#[derive(Args)]
struct MoveArgs {
    old_slug: String,
    new_slug: String,
    locale: Option<Locale>,
    #[arg(short = 'y', long, help = "Assume yes to all prompts")]
    assume_yes: bool,
}

#[derive(Args)]
struct DeleteArgs {
    slug: String,
    locale: Option<Locale>,
    #[arg(short, long, default_value_t = false)]
    recursive: bool,
    #[arg(long)]
    redirect: Option<String>,
    #[arg(short = 'y', long, help = "Assume yes to all prompts")]
    assume_yes: bool,
}

#[derive(Args)]
struct AddRedirectArgs {
    from_url: String,
    to_url: String,
}

#[derive(Args)]
struct ValidateRedirectArgs {
    locales: Option<Vec<Locale>>,
}

#[derive(Args)]
struct FixRedirectArgs {
    locales: Option<Vec<Locale>>,
}

#[derive(Args)]
struct SyncTranslatedContentArgs {
    locales: Option<Vec<Locale>>,
}

#[derive(Args)]
struct UpdateArgs {
    #[arg(long)]
    version: Option<String>,
}

#[derive(Args)]
struct ServeArgs {
    #[arg(long, help = "Caution! Don't use when editing content.")]
    cache: bool,
}

#[derive(Args)]
struct BuildArgs {
    #[arg(value_name = "FILES", help = "Build only content <FILES>")]
    files: Vec<PathBuf>,
    #[arg(
        short = 'f',
        long = "files",
        value_name = "FILES",
        hide = true,
        conflicts_with = "files",
        help = "DEPRECATED: pass file paths as positional arguments instead"
    )]
    files_flag: Vec<PathBuf>,
    #[arg(long, help = "Build only content listed in <FILE_LIST>")]
    file_list: Option<PathBuf>,
    #[arg(
        long,
        value_name = "NEEDLE",
        value_parser = clap::builder::NonEmptyStringValueParser::new(),
        conflicts_with_all = ["files", "files_flag", "file_list"],
        help = "Build only docs whose Markdown source contains <NEEDLE> (ASCII case-insensitive)"
    )]
    grep: Option<String>,
    #[arg(short, long, help = "Abort build on warnings")]
    deny_warnings: bool,
    #[arg(long, help = "Disable caching (only for debugging)")]
    no_cache: bool,
    #[arg(long, help = "Build everything")]
    all: bool,
    #[arg(
        long,
        help = "Build everything available (skips optional content if root not configured)"
    )]
    all_available: bool,
    #[arg(
        long,
        help = "Don't automatically build basics: content, spas, search-index"
    )]
    no_basic: bool,
    #[arg(long, help = "Build content")]
    content: bool,
    #[arg(long, help = "Build spas")]
    spas: bool,
    #[arg(long, help = "Build search-index")]
    search_index: bool,
    #[arg(long, help = "Build contributor spotlights")]
    spotlights: bool,
    #[arg(long, help = "Build blog")]
    blog: bool,
    #[arg(long, help = "Build curriculum")]
    curriculum: bool,
    #[arg(long, help = "Build generic-content")]
    generics: bool,
    #[arg(long, help = "Build sitemaps")]
    sitemaps: bool,
    #[arg(long, help = "Display template statistics (debugging")]
    templ_stats: bool,
    #[arg(
        long,
        num_args = 0..=1,
        default_missing_value = "",
        help = "Write all issues to path <ISSUES> (defaults to BUILD_OUT_ROOT/issues.json)"
    )]
    issues: Option<PathBuf>,
    #[arg(
        long,
        help = "Write per-locale issues to BUILD_OUT_ROOT/{locale}/issues.json"
    )]
    issues_per_locale: bool,
    #[arg(long, help = "Annotate html with 'data-flaw' attributes")]
    data_issues: bool,
    #[arg(long, help = "Add flaws field to index.json for docs")]
    json_issues: bool,
    #[arg(
        long,
        help = "Add live_samples field to index.json docs docs and blog posts"
    )]
    json_live_samples: bool,
    #[arg(long, help = "Skip writing contributors.txt for docs")]
    skip_contributors_txt: bool,
    #[arg(
        short,
        long,
        help = "Noop flag to legacy compatibility (has no effect on build)"
    )]
    noop: bool,
    #[arg(
        long,
        value_delimiter = ',',
        help = "Only build the given locale(s). Repeatable or comma-separated. en-US is always included. Other locales require `content_translated_root`."
    )]
    locale: Option<Vec<Locale>>,
}

#[derive(Debug)]
enum Cache {
    Static,
    Dynamic,
    None,
}

/// Delete cache files for all dependencies to force fresh updates
fn clear_dependencies_last_checked(base_path: &Path) {
    fn remove_last_checked_files(dir: &Path) {
        if let Ok(entries) = fs::read_dir(dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    remove_last_checked_files(&path);
                } else if path.file_name().and_then(|n| n.to_str()) == Some("last_check.json") {
                    if let Err(e) = fs::remove_file(&path) {
                        tracing::warn!("Failed to remove cache file {}: {}", path.display(), e);
                    } else {
                        tracing::debug!("Removed cache file: {}", path.display());
                    }
                }
            }
        }
    }

    if base_path.exists() {
        remove_last_checked_files(base_path);
    }
}

/// Applies one `TemplStatEvent` to the running `known`/`invalid`/`params` aggregates.
///
/// `params` is keyed by `name(param)` and counts invocations that supplied a non-blank value.
///
/// Returns `false` for `Stop`, signalling the receive loop to terminate.
fn ingest_templ_event(
    event: TemplStatEvent,
    known: &mut HashMap<String, HashMap<Locale, usize>>,
    invalid: &mut HashMap<String, HashMap<Locale, usize>>,
    params: &mut HashMap<String, HashMap<Locale, usize>>,
    ignored: &[&str],
) -> bool {
    match event {
        TemplStatEvent::Stop => return false,
        TemplStatEvent::Record {
            name,
            locale,
            known: is_known,
            supplied,
        } => {
            let name = name.to_lowercase();
            if !ignored.contains(&name.as_str()) {
                for param in supplied {
                    *params
                        .entry(format!("{name}({param})"))
                        .or_default()
                        .entry(locale)
                        .or_insert(0) += 1;
                }
                let bucket = if is_known { known } else { invalid };
                *bucket.entry(name).or_default().entry(locale).or_insert(0) += 1;
            }
        }
    }
    true
}

fn into_sorted_templ_stats(
    stats: HashMap<String, HashMap<Locale, usize>>,
) -> Vec<(String, usize, HashMap<Locale, usize>)> {
    let mut out: Vec<_> = stats
        .into_iter()
        .map(|(name, per_locale)| {
            let total: usize = per_locale.values().sum();
            (name, total, per_locale)
        })
        .collect();
    out.sort_by(|(a_name, a_total, _), (b_name, b_total, _)| {
        b_total.cmp(a_total).then_with(|| a_name.cmp(b_name))
    });
    out
}

/// `name(param)` keys of used templates' parameters that no invocation supplied.
///
/// Parameters of unused templates are left to `templ unused`.
fn unused_params(
    templs: impl IntoIterator<Item = (String, &'static [&'static str])>,
    used: &HashSet<&str>,
    params: &[(String, usize, HashMap<Locale, usize>)],
) -> Vec<String> {
    let supplied: HashSet<&str> = params.iter().map(|(key, _, _)| key.as_str()).collect();
    let mut unused: Vec<String> = templs
        .into_iter()
        .filter(|(name, _)| used.contains(name.as_str()))
        .flat_map(|(name, params)| params.iter().map(move |p| format!("{name}({p})")))
        .filter(|key| !supplied.contains(key.as_str()))
        .collect();
    unused.sort();
    unused
}

/// `params` rows supplied only in translated-content, for templates used in en-US.
///
/// Parameters of translated-only templates are left to `templ translated-only`.
fn translated_only_params<'a>(
    params: &'a [(String, usize, HashMap<Locale, usize>)],
    known: &[(String, usize, HashMap<Locale, usize>)],
) -> Vec<(&'a str, usize, &'a HashMap<Locale, usize>)> {
    let used_in_en_us: HashSet<&str> = known
        .iter()
        .filter(|(_, _, per_locale)| per_locale.contains_key(&Locale::EnUs))
        .map(|(name, _, _)| name.as_str())
        .collect();
    params
        .iter()
        .filter(|(key, _, per_locale)| {
            let templ = key.split('(').next().unwrap_or(key);
            !per_locale.contains_key(&Locale::EnUs) && used_in_en_us.contains(templ)
        })
        .map(|(key, total, per_locale)| (key.as_str(), *total, per_locale))
        .collect()
}

fn print_templ_locales_section<'a, I>(label: &str, rows: I)
where
    I: IntoIterator<Item = (&'a str, usize, &'a HashMap<Locale, usize>)>,
    I::IntoIter: ExactSizeIterator,
{
    let rows = rows.into_iter();
    info!("--- {label} ({}) ---", rows.len());
    let mut tw = TabWriter::new(vec![]);
    for (i, (name, count, per_locale)) in rows.enumerate() {
        let mut locales: Vec<&str> = per_locale.keys().map(|l| l.as_url_str()).collect();
        locales.sort();
        writeln!(
            &mut tw,
            "{:2}\t{name}\t{count:4}\t{}",
            i + 1,
            locales.join(", ")
        )
        .expect("unable to write");
    }
    info!("{}", String::from_utf8_lossy(&tw.into_inner().unwrap()));
}

/// Normalize a user-supplied `--locale` list: always include en-US,
/// deduplicate, and sort for stable iteration.
fn finalize_requested_locales(input: &[Locale]) -> Vec<Locale> {
    let mut set: Vec<Locale> = input.to_vec();
    if !set.contains(&Locale::EnUs) {
        set.push(Locale::EnUs);
    }
    set.sort();
    set.dedup();
    set
}

/// Validate a `--locale` argument list: reject locales not in `Locale::translated()` and
/// require `content_translated_root` for any non-en-US locale.
fn validate_locale_arg(locales: &[Locale]) -> Result<(), Error> {
    let needs_translated = locales.iter().any(|l| *l != Locale::EnUs);
    if needs_translated && content_translated_root().is_none() {
        return Err(anyhow!(
            "--locale requires content_translated_root to be configured for non en-US locales"
        ));
    }
    let active = Locale::translated();
    let invalid: Vec<&str> = locales
        .iter()
        .filter(|l| **l != Locale::EnUs && !active.contains(l))
        .map(|l| l.as_url_str())
        .collect();
    if !invalid.is_empty() {
        return Err(anyhow!(
            "--locale: unsupported locale(s): {}. Supported: en-US, {}",
            invalid.join(", "),
            active
                .iter()
                .map(|l| l.as_url_str())
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    Ok(())
}

fn fmt_secs(d: Duration) -> String {
    format!("{:.3}s", d.as_secs_f64())
}

fn main() -> Result<(), Error> {
    if let Ok(env_file) = dotenvy::from_filename(
        env::var("DOT_FILE")
            .map(Cow::Owned)
            .unwrap_or(Cow::Borrowed(".env"))
            .as_ref(),
    ) {
        info!("Using env_file: {}", env_file.display())
    }
    let cli = Cli::parse();
    if !cli.verbose.is_silent() {
        eprintln!("rari {}", cargo_crate_version!());
    }
    let fmt_filter =
        filter::Targets::new().with_target("rari_doc", cli.verbose.tracing_level_filter());

    let cli_level = if cli.verbose.is_silent() {
        LevelFilter::OFF
    } else {
        LevelFilter::INFO
    };
    let cli_filter = filter::Targets::new()
        .with_target("rari", cli_level)
        .with_target("rari_tools", cli_level)
        .with_target("rari_deps", cli_level)
        .with_target("rari_doc", LevelFilter::OFF);

    let memory_filter = filter::Targets::new()
        .with_target("rari_doc", Level::WARN)
        .with_target("rari", Level::WARN);

    let memory_layer = IN_MEMORY.clone();
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::fmt::layer()
                .without_time()
                .with_filter(fmt_filter),
        )
        .with(
            tracing_subscriber::fmt::layer()
                .without_time()
                .with_level(false)
                .compact()
                .with_target(false)
                .with_filter(cli_filter),
        )
        .with(memory_layer.clone().with_filter(memory_filter))
        .init();

    if cli.force_updates {
        tracing::info!("Forcing update of all dependencies...");
        clear_dependencies_last_checked(rari_types::globals::data_dir());
    }

    if !cli.skip_updates {
        rari_deps::webref_css::update_webref_css(rari_types::globals::data_dir())?;
        rari_deps::web_features::update_web_features(rari_types::globals::data_dir())?;
        rari_deps::developer_signals::update_developer_signals(rari_types::globals::data_dir())?;
        rari_deps::bcd::update_bcd(rari_types::globals::data_dir())?;
        rari_deps::mdn_data::update_mdn_data(rari_types::globals::data_dir())?;
        rari_deps::web_ext_examples::update_web_ext_examples(rari_types::globals::data_dir())?;
        rari_deps::popularities::update_popularities(rari_types::globals::data_dir())?;
    }

    match cli.command {
        Commands::Build(args) => {
            let mut settings = Settings::new()?;
            settings.deny_warnings = args.deny_warnings;
            settings.cache_content = !args.no_cache;
            settings.data_issues = args.data_issues;
            settings.json_issues = args.json_issues;
            settings.json_live_samples = args.json_live_samples;
            settings.skip_contributors_txt = args.skip_contributors_txt;
            let _ = SETTINGS.set(settings);

            if !args.files_flag.is_empty() {
                tracing::warn!(
                    ignore = true,
                    "`-f`/`--files` is deprecated and will be removed in a future release; pass file paths as positional arguments instead",
                );
            }
            let (oks, errs): (Vec<_>, Vec<_>) = args
                .files
                .iter()
                .chain(args.files_flag.iter())
                .map(|path| {
                    path.canonicalize().map_err(|e| {
                        let msg = e.to_string();
                        let trimmed = msg.split(" (os error").next().unwrap_or(&msg);
                        anyhow!("{}: {}", path.display(), trimmed)
                    })
                })
                .partition(Result::is_ok);
            if !errs.is_empty() {
                let header = if errs.len() == 1 {
                    "<FILES> contains an invalid value"
                } else {
                    "<FILES> contains invalid values"
                };
                let details = errs
                    .into_iter()
                    .map(|r| format!("  - {}", r.unwrap_err()))
                    .collect::<Vec<_>>()
                    .join("\n");
                return Err(anyhow!("{header}:\n{details}"));
            }
            let mut arg_files: Vec<PathBuf> = oks.into_iter().map(Result::unwrap).collect();

            if let Some(file_list) = args.file_list {
                arg_files.extend(
                    read_to_string(&file_list)?
                        .lines()
                        .filter(|s| !s.is_empty())
                        .map(|line| Ok(PathBuf::from_str(line)?.canonicalize()?))
                        .collect::<Result<Vec<PathBuf>, Error>>()?,
                );
            }

            let requested_locales: Option<Vec<Locale>> =
                args.locale.as_deref().map(finalize_requested_locales);

            if let Some(locales) = &requested_locales {
                validate_locale_arg(locales)?;
            }

            if let Some(needle) = args.grep.as_deref() {
                let matches = rari_doc::walker::grep_doc_files(
                    needle,
                    LocaleFilter::from(requested_locales.as_deref()),
                )?;
                info!(
                    "--grep matched {} {}",
                    matches.len(),
                    if matches.len() == 1 { "file" } else { "files" },
                );
                if matches.is_empty() {
                    info!("nothing to build");
                    return Ok(());
                }
                arg_files.extend(matches);
            }

            let full_build = arg_files.is_empty()
                && (args.all || args.all_available || !args.no_basic || args.content);
            let multi_locale = full_build && content_translated_root().is_some();

            let templ_stats = if args.templ_stats {
                let (tx, rx) = channel::<TemplStatEvent>();
                TEMPL_RECORDER_SENDER
                    .set(tx.clone())
                    .expect("unable to create templ recorder");
                // `echo` is a test-only template that never appears in real content;
                // suppress it from every section so it does not show up as unused.
                const IGNORED: &[&str] = &["echo"];
                let recorder_handler = spawn(move || {
                    let mut known: HashMap<String, HashMap<Locale, usize>> = HashMap::new();
                    let mut invalid: HashMap<String, HashMap<Locale, usize>> = HashMap::new();
                    let mut params: HashMap<String, HashMap<Locale, usize>> = HashMap::new();
                    while let Ok(event) = rx.recv() {
                        if !ingest_templ_event(
                            event,
                            &mut known,
                            &mut invalid,
                            &mut params,
                            IGNORED,
                        ) {
                            break;
                        }
                    }

                    let known_sorted = into_sorted_templ_stats(known);
                    let invalid_sorted = into_sorted_templ_stats(invalid);

                    info!("--- templ summary ({}) ---", known_sorted.len());
                    let mut tw = TabWriter::new(vec![]);
                    for (i, (templ, count, _)) in known_sorted.iter().enumerate() {
                        writeln!(&mut tw, "{:2}\t{templ}\t{count:4}", i + 1)
                            .expect("unable to write");
                    }
                    info!("{}", String::from_utf8_lossy(&tw.into_inner().unwrap()));

                    print_templ_locales_section(
                        "templ invalid",
                        invalid_sorted
                            .iter()
                            .map(|(name, count, per_locale)| (name.as_str(), *count, per_locale)),
                    );

                    let seen: HashSet<&str> =
                        known_sorted.iter().map(|(n, _, _)| n.as_str()).collect();

                    if full_build {
                        let mut unused: Vec<String> = TEMPL_MAP
                            .iter()
                            .map(|t| t.name.replace('-', "_").to_lowercase())
                            .filter(|n| {
                                !seen.contains(n.as_str()) && !IGNORED.contains(&n.as_str())
                            })
                            .collect();
                        unused.sort();
                        info!("--- templ unused ({}) ---", unused.len());
                        let mut tw = TabWriter::new(vec![]);
                        for (i, name) in unused.iter().enumerate() {
                            writeln!(&mut tw, "{:2}\t{name}", i + 1).expect("unable to write");
                        }
                        info!("{}", String::from_utf8_lossy(&tw.into_inner().unwrap()));
                    }

                    let params_sorted = into_sorted_templ_stats(params);

                    if full_build {
                        let unused_params = unused_params(
                            TEMPL_MAP
                                .iter()
                                .map(|t| (t.name.replace('-', "_").to_lowercase(), t.params)),
                            &seen,
                            &params_sorted,
                        );
                        info!("--- templ params unused ({}) ---", unused_params.len());
                        let mut tw = TabWriter::new(vec![]);
                        for (i, name) in unused_params.iter().enumerate() {
                            writeln!(&mut tw, "{:2}\t{name}", i + 1).expect("unable to write");
                        }
                        info!("{}", String::from_utf8_lossy(&tw.into_inner().unwrap()));
                    }

                    if multi_locale {
                        print_templ_locales_section(
                            "templ params translated-only",
                            translated_only_params(&params_sorted, &known_sorted),
                        );

                        let mut translated_only: Vec<(&str, usize, &HashMap<Locale, usize>)> =
                            known_sorted
                                .iter()
                                .filter_map(|(name, total, per_locale)| {
                                    (!per_locale.contains_key(&Locale::EnUs)).then_some((
                                        name.as_str(),
                                        *total,
                                        per_locale,
                                    ))
                                })
                                .collect();
                        translated_only.sort_by(|(a_name, a_total, _), (b_name, b_total, _)| {
                            b_total.cmp(a_total).then_with(|| a_name.cmp(b_name))
                        });
                        print_templ_locales_section(
                            "templ translated-only",
                            translated_only.iter().copied(),
                        );
                    }
                });
                Some((recorder_handler, tx))
            } else {
                None
            };

            let cache = match (arg_files.is_empty(), args.no_cache) {
                (_, true) => Cache::None,
                (true, false) => Cache::Static,
                (false, false) => Cache::Dynamic,
            };

            if matches!(cache, Cache::Dynamic) {
                CACHED_DOC_PAGE_FILES.set(Arc::new(DashMap::new())).unwrap();
            }
            let mut urls = Vec::new();
            let mut docs = Vec::new();
            if let Some(locales) = &requested_locales {
                info!(
                    "Building locale(s): {} 🛠️",
                    locales
                        .iter()
                        .map(|l| l.as_url_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                );
            } else {
                info!("Building everything 🛠️");
            }
            let locale_filter = LocaleFilter::from(requested_locales.as_deref());
            if args.all
                || args.all_available
                || !args.no_basic
                || args.content
                || !arg_files.is_empty()
            {
                let start = std::time::Instant::now();
                docs = if !arg_files.is_empty() {
                    read_docs_parallel::<Page, Doc>(&arg_files, None)?
                } else if args.no_cache {
                    let mut files: Vec<PathBuf> = vec![content_root().to_path_buf()];
                    if let Some(translated_root) = content_translated_root() {
                        files.extend(translated_locale_paths(translated_root, locale_filter));
                    }
                    read_docs_parallel::<Page, Doc>(&files, None)?
                } else {
                    read_and_cache_doc_pages(locale_filter)?
                };
                info!(
                    "Took: {: >8} for reading {} docs",
                    fmt_secs(start.elapsed()),
                    docs.len()
                );
            }
            if args.all || args.all_available || !args.no_basic || args.spas {
                let start = std::time::Instant::now();
                let spas = build_spas(locale_filter)?;
                let num = spas.len();
                urls.extend(spas);
                info!(
                    "Took: {: >8} to build spas ({num})",
                    fmt_secs(start.elapsed()),
                );
            }
            if args.all
                || args.all_available
                || !args.no_basic
                || args.content
                || !arg_files.is_empty()
            {
                let start = std::time::Instant::now();
                let (docs, meta) = build_docs(&docs)?;
                build_top_level_meta(meta)?;
                let num = docs.len();
                urls.extend(docs);
                info!(
                    "Took: {: >8} to build content docs ({num})",
                    fmt_secs(start.elapsed())
                );
            }
            if args.all || args.all_available || !args.no_basic || args.search_index {
                let start = std::time::Instant::now();
                build_search_index(&docs)?;
                info!(
                    "Took: {: >8} to build search index",
                    fmt_secs(start.elapsed())
                );
            }
            if args.all || args.generics || (args.all_available && generic_content_root().is_some())
            {
                let start = std::time::Instant::now();
                let generic_pages = build_generic_pages()?;
                let num = generic_pages.len();
                urls.extend(generic_pages);
                info!(
                    "Took: {: >8} to build generic pages ({num})",
                    fmt_secs(start.elapsed())
                );
            }
            if args.all || args.curriculum || (args.all_available && curriculum_root().is_some()) {
                let start = std::time::Instant::now();
                let curriculum_pages = build_curriculum_pages()?;
                let num = curriculum_pages.len();
                urls.extend(curriculum_pages);
                info!(
                    "Took: {: >8} to build curriculum pages ({num})",
                    fmt_secs(start.elapsed())
                );
            }
            if args.all || args.blog || (args.all_available && blog_root().is_some()) {
                let start = std::time::Instant::now();
                let blog_pages = build_blog_pages()?;
                let num = blog_pages.len();
                urls.extend(blog_pages);
                info!(
                    "Took: {: >8} to build blog ({num})",
                    fmt_secs(start.elapsed())
                );
            }
            if args.all
                || args.spotlights
                || (args.all_available && contributor_spotlight_root().is_some())
            {
                let start = std::time::Instant::now();
                let contributor_spotlight_pages = build_contributor_spotlight_pages()?;
                let num = contributor_spotlight_pages.len();
                urls.extend(contributor_spotlight_pages);
                info!(
                    "Took: {: >8} to build contributor spotlights ({num})",
                    fmt_secs(start.elapsed())
                );
            }
            let total_files = urls.len();
            if args.all || args.all_available || args.sitemaps && !urls.is_empty() {
                let sitemaps = Sitemaps { sitemap_meta: urls };
                let start = std::time::Instant::now();
                let out_path = build_out_root()?;
                fs::create_dir_all(out_path).unwrap();
                sitemaps.write_all_sitemaps(out_path)?;
                info!(
                    "Took: {: >8} to write sitemaps ({})",
                    fmt_secs(start.elapsed()),
                    sitemaps.sitemap_meta.len()
                );
            }
            if let Some((recorder_handler, tx)) = templ_stats {
                tx.send(TemplStatEvent::Stop)?;
                recorder_handler
                    .join()
                    .expect("unable to close templ recorder");
            }

            let events = memory_layer.get_events();
            let num_files = events.len();
            let num_issues: usize = events.iter().map(|e| e.value().len()).sum();

            if num_issues > 0 {
                info!(
                    "Found {} issues in {} of {} files",
                    num_issues, num_files, total_files
                );
                let mut by_locale: std::collections::BTreeMap<Option<Locale>, (usize, usize)> =
                    std::collections::BTreeMap::new();
                for entry in events.iter() {
                    let locale = locale_and_typ_from_path(Path::new(entry.key()))
                        .ok()
                        .map(|(l, _)| l);
                    let stats = by_locale.entry(locale).or_default();
                    stats.0 += 1;
                    stats.1 += entry.value().len();
                }
                let unknown = by_locale.remove(&None);
                for (locale, (files, issues)) in &by_locale {
                    if let Some(locale) = locale {
                        info!(
                            "  {}: {} issues in {} files",
                            locale.as_url_str(),
                            issues,
                            files
                        );
                    }
                }
                if let Some((files, issues)) = unknown {
                    info!("  unknown: {} issues in {} files", issues, files);
                }
            } else {
                info!("No issues found in {} files", total_files);
            }

            if let Some(issues_path) = args.issues {
                let issues_path = if issues_path.as_os_str().is_empty() {
                    build_out_root()?.join("issues.json")
                } else {
                    issues_path
                };
                let file = File::create(&issues_path).unwrap();
                let mut buffed = BufWriter::new(file);
                serde_json::to_writer_pretty(&mut buffed, &memory_layer.sorted_issues()).unwrap();
            }

            if args.issues_per_locale {
                let mut by_locale: std::collections::BTreeMap<
                    Locale,
                    std::collections::BTreeMap<String, Vec<rari_doc::issues::Issue>>,
                > = std::collections::BTreeMap::new();
                for (file, issues) in memory_layer.sorted_issues() {
                    if let Ok((locale, _)) = locale_and_typ_from_path(Path::new(&file)) {
                        by_locale.entry(locale).or_default().insert(file, issues);
                    }
                }
                let out_root = build_out_root()?;
                for (locale, issues) in &by_locale {
                    let dir = out_root.join(locale.as_folder_str());
                    fs::create_dir_all(&dir).unwrap();
                    let out_file = dir.join("issues.json");
                    let file = File::create(&out_file).unwrap();
                    let mut buffed = BufWriter::new(file);
                    serde_json::to_writer_pretty(&mut buffed, issues).unwrap();
                }
            }
        }
        Commands::Serve(args) => {
            let mut settings = Settings::new()?;
            settings.cache_content = args.cache;
            settings.data_issues = true;
            settings.blog_unpublished = true;
            settings.json_live_samples = true;
            let _ = SETTINGS.set(settings);
            serve::serve()?
        }
        Commands::Lsp => {
            let mut settings = Settings::new()?;
            settings.cache_content = true;
            settings.data_issues = true;
            settings.blog_unpublished = true;
            let _ = SETTINGS.set(settings);
            read_and_cache_doc_pages(LocaleFilter::All)?;
            rari_lsp::run()?
        }
        Commands::GitHistory => {
            info!("Gathering history 📜");
            let start = std::time::Instant::now();
            gather_history()?;
            info!("Took: {: >8}", fmt_secs(start.elapsed()));
        }
        Commands::Content(content_subcommand) => match content_subcommand {
            ContentSubcommand::Move(args) => {
                r#move(&args.old_slug, &args.new_slug, args.locale, args.assume_yes)?;
            }
            ContentSubcommand::Delete(args) => {
                remove(
                    &args.slug,
                    args.locale,
                    args.recursive,
                    args.redirect.as_deref(),
                    args.assume_yes,
                )?;
            }
            ContentSubcommand::AddRedirect(args) => {
                add_redirect(&args.from_url, &args.to_url)?;
            }
            ContentSubcommand::SyncTranslatedContent(args) => {
                let locales = args.locales.as_deref().unwrap_or(Locale::translated());
                sync_translated_content(locales, cli.verbose.is_present())?;
            }
            ContentSubcommand::FmtSidebars => {
                fmt_sidebars()?;
            }
            ContentSubcommand::SyncSidebars => {
                sync_sidebars()?;
            }
            ContentSubcommand::FixRedirects(args) => {
                fix_redirects(args.locales.as_deref())?;
            }
            ContentSubcommand::ValidateRedirects(args) => {
                validate_redirects(args.locales.as_deref())?;
            }
            ContentSubcommand::Inventory => {
                gather_inventory()?;
            }
            ContentSubcommand::FixFlaws(args) => {
                let mut settings = Settings::new()?;
                settings.cache_content = true;
                let _ = SETTINGS.set(settings);

                // Determine which content types to fix
                // Default to content if no flags specified
                let fix_content = args.all
                    || args.content
                    || (!args.blog && !args.curriculum && !args.spotlights && !args.generics);
                let fix_blog = args.all || args.blog;
                let fix_curriculum = args.all || args.curriculum;
                let fix_spotlights = args.all || args.spotlights;
                let fix_generics = args.all || args.generics;

                let mut all_pages = Vec::new();

                if let Some(locale) = args.locale {
                    validate_locale_arg(&[locale])?;
                }

                // Collect content pages
                if fix_content {
                    let start = std::time::Instant::now();
                    let locale_filter =
                        LocaleFilter::from(args.locale.as_ref().map(std::slice::from_ref));
                    let docs = read_and_cache_doc_pages(locale_filter)?;
                    info!(
                        "Took: {: >8} for reading {} content pages",
                        fmt_secs(start.elapsed()),
                        docs.len()
                    );
                    all_pages.extend(docs);
                }

                // Collect blog posts
                if fix_blog {
                    let start = std::time::Instant::now();
                    let blog_pages: Vec<Page> = blog_files().posts.values().cloned().collect();
                    info!(
                        "Took: {: >8} for reading {} blog posts",
                        fmt_secs(start.elapsed()),
                        blog_pages.len()
                    );
                    all_pages.extend(blog_pages);
                }

                // Collect curriculum pages
                if fix_curriculum {
                    let start = std::time::Instant::now();
                    let curriculum_pages: Vec<Page> =
                        curriculum_files().by_url.values().cloned().collect();
                    info!(
                        "Took: {: >8} for reading {} curriculum pages",
                        fmt_secs(start.elapsed()),
                        curriculum_pages.len()
                    );
                    all_pages.extend(curriculum_pages);
                }

                // Collect contributor spotlight pages
                if fix_spotlights {
                    let start = std::time::Instant::now();
                    let spotlight_pages: Vec<Page> =
                        contributor_spotlight_files().values().cloned().collect();
                    info!(
                        "Took: {: >8} for reading {} contributor spotlight pages",
                        fmt_secs(start.elapsed()),
                        spotlight_pages.len()
                    );
                    all_pages.extend(spotlight_pages);
                }

                // Collect generic content pages
                if fix_generics {
                    let start = std::time::Instant::now();
                    let generic_pages: Vec<Page> =
                        generic_content_files().values().cloned().collect();
                    info!(
                        "Took: {: >8} for reading {} generic content pages",
                        fmt_secs(start.elapsed()),
                        generic_pages.len()
                    );
                    all_pages.extend(generic_pages);
                }

                // Fix flaws in all collected pages
                let start = std::time::Instant::now();
                let fixed = fix_all(&all_pages, args.locale)?;
                info!(
                    "Took: {: >8} for fixing {} pages (fixed {})",
                    fmt_secs(start.elapsed()),
                    all_pages.len(),
                    fixed.len()
                );
            }
        },
        Commands::Update(args) => update(args.version)?,
        Commands::ExportSchema(args) => export_schema(args)?,
    }
    Ok(())
}

fn export_schema(args: ExportSchemaArgs) -> Result<(), Error> {
    let out_path = args
        .output_file
        .unwrap_or_else(|| PathBuf::from("schema.json"));
    let schema = schemars::generate::SchemaSettings::default()
        .for_serialize()
        .into_generator()
        .into_root_schema_for::<BuiltPage>();
    fs::write(out_path, serde_json::to_string_pretty(&schema)?)?;
    Ok(())
}

fn update(version: Option<String>) -> Result<(), Error> {
    let mut rel_builder = self_update::backends::github::ReleaseList::configure();
    rel_builder.repo_owner("mdn");

    let releases = rel_builder.repo_name("rari").build()?.fetch()?;

    let mut update_builder = self_update::backends::github::Update::configure();
    update_builder
        .repo_owner("mdn")
        .repo_name("rari")
        .bin_name("rari")
        .show_output(false)
        .no_confirm(true)
        .show_download_progress(true)
        .current_version(cargo_crate_version!());
    // Use GH_TOKEN or GITHUB_TOKEN if set to avoid rate limiting.
    if let Ok(gh_token) = env::var("GH_TOKEN").or_else(|_| env::var("GITHUB_TOKEN")) {
        update_builder.auth_token(gh_token.as_str());
    }
    let target_release = if let Some(version) = version {
        if let Some(release) = releases.iter().find(|release| release.version == version) {
            update_builder.target_version_tag(&release.name);
            Some(release)
        } else {
            return Err(anyhow!("No version {version}"));
        }
    } else {
        None
    };
    let update = update_builder.build()?;
    let latest = update.get_latest_release().ok();

    let target_version = match (&latest, &target_release) {
        (None, None) => return Err(anyhow!("No latest release, specify a version!")),
        (None, Some(target)) => {
            info!("Updating rari to {}", target.version);
            &target.version
        }
        (Some(latest), None) => {
            info!("Updating rari to {} (latest)", latest.version);
            &latest.version
        }
        (Some(latest), Some(target)) if latest.version == target.version => {
            info!("Updating rari to {} (latest)", latest.version);
            &latest.version
        }
        (Some(latest), Some(target)) => {
            info!(
                "Updating rari to {} (latest {})",
                target.version, latest.version
            );
            &target.version
        }
    };

    info!("rari `{target_version}` will be downloaded/extracted.");
    info!(
        "The current rari ({}) at version `{}` will be replaced.",
        update.bin_install_path().to_string_lossy(),
        update.current_version()
    );
    if !Confirm::with_theme(&ColorfulTheme::default())
        .with_prompt("Do you want to continue?")
        .default(true)
        .interact()
        .unwrap_or_default()
    {
        return Err(anyhow!("Update aborted"));
    }
    let status = update.update()?;
    info!("\n\nrari updated to `{}`", status.version());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(name: &str, locale: Locale, known: bool) -> TemplStatEvent {
        TemplStatEvent::Record {
            name: name.to_string(),
            locale,
            known,
            supplied: vec![],
        }
    }

    #[test]
    fn ingest_templ_event_routes_known_and_invalid() {
        let mut known = HashMap::new();
        let mut invalid = HashMap::new();
        let mut params = HashMap::new();
        assert!(ingest_templ_event(
            record("Compat", Locale::EnUs, true),
            &mut known,
            &mut invalid,
            &mut params,
            &[],
        ));
        assert!(ingest_templ_event(
            record("typo_macro", Locale::Fr, false),
            &mut known,
            &mut invalid,
            &mut params,
            &[],
        ));
        assert_eq!(known["compat"][&Locale::EnUs], 1);
        assert_eq!(invalid["typo_macro"][&Locale::Fr], 1);
        assert!(!known.contains_key("typo_macro"));
        assert!(!invalid.contains_key("compat"));
    }

    #[test]
    fn ingest_templ_event_lowercases_and_accumulates_per_locale() {
        let mut known = HashMap::new();
        let mut invalid = HashMap::new();
        let mut params = HashMap::new();
        for event in [
            record("CSSxRef", Locale::EnUs, true),
            record("cssxref", Locale::EnUs, true),
            record("CSSXREF", Locale::Fr, true),
        ] {
            ingest_templ_event(event, &mut known, &mut invalid, &mut params, &[]);
        }
        assert_eq!(known["cssxref"][&Locale::EnUs], 2);
        assert_eq!(known["cssxref"][&Locale::Fr], 1);
        assert!(invalid.is_empty());
    }

    #[test]
    fn ingest_templ_event_skips_ignored_names() {
        let mut known = HashMap::new();
        let mut invalid = HashMap::new();
        let mut params = HashMap::new();
        ingest_templ_event(
            TemplStatEvent::Record {
                name: "Echo".to_string(),
                locale: Locale::EnUs,
                known: true,
                supplied: vec!["text"],
            },
            &mut known,
            &mut invalid,
            &mut params,
            &["echo"],
        );
        assert!(known.is_empty());
        assert!(invalid.is_empty());
        assert!(params.is_empty());
    }

    #[test]
    fn ingest_templ_event_returns_false_on_stop() {
        let mut known = HashMap::new();
        let mut invalid = HashMap::new();
        let mut params = HashMap::new();
        assert!(!ingest_templ_event(
            TemplStatEvent::Stop,
            &mut known,
            &mut invalid,
            &mut params,
            &[],
        ));
    }

    #[test]
    fn ingest_templ_event_counts_supplied_params_per_locale() {
        let mut known = HashMap::new();
        let mut invalid = HashMap::new();
        let mut params = HashMap::new();
        for (locale, supplied) in [
            (Locale::EnUs, vec!["api", "label"]),
            (Locale::Fr, vec!["api"]),
        ] {
            let event = TemplStatEvent::Record {
                name: "DOMxRef".to_string(),
                locale,
                known: true,
                supplied,
            };
            ingest_templ_event(event, &mut known, &mut invalid, &mut params, &[]);
        }
        assert_eq!(params["domxref(api)"][&Locale::EnUs], 1);
        assert_eq!(params["domxref(api)"][&Locale::Fr], 1);
        assert_eq!(params["domxref(label)"][&Locale::EnUs], 1);
        assert!(!params["domxref(label)"].contains_key(&Locale::Fr));
        assert!(!params.contains_key("domxref(anchor)"));
    }

    fn stats(rows: &[(&str, &[Locale])]) -> Vec<(String, usize, HashMap<Locale, usize>)> {
        rows.iter()
            .map(|(name, locales)| {
                let per_locale: HashMap<Locale, usize> =
                    locales.iter().map(|locale| (*locale, 1)).collect();
                (name.to_string(), locales.len(), per_locale)
            })
            .collect()
    }

    #[test]
    fn unused_params_lists_unsupplied_params_of_used_templates() {
        struct Case {
            name: &'static str,
            used: &'static [&'static str],
            supplied: &'static [&'static str],
            expected: &'static [&'static str],
        }

        let templs: [(&str, &'static [&'static str]); 2] = [
            ("cssxref", &["name", "label", "_old"]),
            ("glossary", &["term", "label"]),
        ];
        let cases = [
            Case {
                name: "all supplied",
                used: &["cssxref", "glossary"],
                supplied: &[
                    "cssxref(name)",
                    "cssxref(label)",
                    "cssxref(_old)",
                    "glossary(term)",
                    "glossary(label)",
                ],
                expected: &[],
            },
            Case {
                name: "unsupplied, sorted",
                used: &["cssxref", "glossary"],
                supplied: &["cssxref(name)", "glossary(term)"],
                expected: &["cssxref(_old)", "cssxref(label)", "glossary(label)"],
            },
            Case {
                name: "unused template skipped",
                used: &["cssxref"],
                supplied: &["cssxref(name)", "cssxref(label)", "cssxref(_old)"],
                expected: &[],
            },
        ];
        for case in cases {
            let used: HashSet<&str> = case.used.iter().copied().collect();
            let supplied: Vec<(&str, &[Locale])> = case
                .supplied
                .iter()
                .map(|key| (*key, &[Locale::EnUs][..]))
                .collect();
            let actual = unused_params(
                templs.iter().map(|(n, p)| (n.to_string(), *p)),
                &used,
                &stats(&supplied),
            );
            assert_eq!(actual, case.expected, "{}", case.name);
        }
    }

    #[test]
    fn translated_only_params_requires_en_us_template_usage() {
        struct Case {
            name: &'static str,
            known: Vec<(&'static str, &'static [Locale])>,
            params: Vec<(&'static str, &'static [Locale])>,
            expected: &'static [&'static str],
        }

        let cases = vec![
            Case {
                name: "supplied in en-US",
                known: vec![("cssxref", &[Locale::EnUs, Locale::Fr])],
                params: vec![("cssxref(label)", &[Locale::EnUs, Locale::Fr])],
                expected: &[],
            },
            Case {
                name: "supplied in translated-content only",
                known: vec![("cssxref", &[Locale::EnUs, Locale::Fr])],
                params: vec![("cssxref(label)", &[Locale::Fr])],
                expected: &["cssxref(label)"],
            },
            Case {
                name: "translated-only template skipped",
                known: vec![("oldmacro", &[Locale::Fr])],
                params: vec![("oldmacro(label)", &[Locale::Fr])],
                expected: &[],
            },
        ];
        for case in cases {
            let known = stats(&case.known);
            let params = stats(&case.params);
            let actual: Vec<&str> = translated_only_params(&params, &known)
                .into_iter()
                .map(|(key, _, _)| key)
                .collect();
            assert_eq!(actual, case.expected, "{}", case.name);
        }
    }

    #[test]
    fn into_sorted_templ_stats_orders_by_count_then_name() {
        let mut stats: HashMap<String, HashMap<Locale, usize>> = HashMap::new();
        stats.insert("zeta".into(), HashMap::from([(Locale::EnUs, 3)]));
        stats.insert("alpha".into(), HashMap::from([(Locale::EnUs, 5)]));
        stats.insert("beta".into(), HashMap::from([(Locale::EnUs, 5)]));
        stats.insert(
            "gamma".into(),
            HashMap::from([(Locale::EnUs, 2), (Locale::Fr, 1)]),
        );

        let sorted = into_sorted_templ_stats(stats);
        let names: Vec<&str> = sorted.iter().map(|(n, _, _)| n.as_str()).collect();
        let totals: Vec<usize> = sorted.iter().map(|(_, t, _)| *t).collect();

        assert_eq!(names, ["alpha", "beta", "gamma", "zeta"]);
        assert_eq!(totals, [5, 5, 3, 3]);
    }

    #[test]
    fn finalize_requested_locales_injects_en_us() {
        let out = finalize_requested_locales(&[Locale::Fr]);
        assert!(out.contains(&Locale::EnUs));
        assert!(out.contains(&Locale::Fr));
    }

    #[test]
    fn finalize_requested_locales_idempotent_for_en_us_only() {
        assert_eq!(
            finalize_requested_locales(&[Locale::EnUs]),
            vec![Locale::EnUs]
        );
    }

    #[test]
    fn finalize_requested_locales_dedups_and_sorts() {
        let out = finalize_requested_locales(&[Locale::Fr, Locale::EnUs, Locale::Fr]);
        let mut expected = vec![Locale::EnUs, Locale::Fr];
        expected.sort();
        assert_eq!(out, expected);
    }

    #[test]
    fn finalize_requested_locales_empty_input_still_injects_en_us() {
        assert_eq!(finalize_requested_locales(&[]), vec![Locale::EnUs]);
    }

    #[test]
    fn test_fmt_secs() {
        struct Case {
            name: &'static str,
            input: Duration,
            expected: &'static str,
        }
        let cases = vec![
            Case {
                name: "sub-ms",
                input: Duration::from_micros(400),
                expected: "0.000s",
            },
            Case {
                name: "ms",
                input: Duration::from_micros(4719),
                expected: "0.005s",
            },
            Case {
                name: "hundreds of ms",
                input: Duration::from_micros(250_382),
                expected: "0.250s",
            },
            Case {
                name: "seconds",
                input: Duration::from_millis(25_281),
                expected: "25.281s",
            },
            Case {
                name: "hundreds of seconds",
                input: Duration::from_millis(999_999),
                expected: "999.999s",
            },
        ];
        for case in cases {
            assert_eq!(fmt_secs(case.input), case.expected, "{}", case.name);
        }
    }
}
