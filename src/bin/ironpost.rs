//! The command line for ironpost, a thin shell over the core.
//!
//! The three commands are check and log and audit. The check command reads
//! one policy and one call, prints the decision record as one
//! canonical JSON line, and appends that record to the audit log
//! before the decision counts as delivered. The audit command
//! reads one audit log whole and prints the sampling report as
//! one canonical JSON line, and it decides nothing. Exit codes carry the
//! outcome. Zero for an allow or a rewrite and for an audit
//! report printed, one for a deny from any source and for an escalate and for corruption found by
//! the log command or the audit command, and
//! two for a caller error. The argument surface mirrors the
//! Python argparse surface, its subcommands and required options
//! and its acceptance of unambiguous option prefixes and of the
//! equals form for an option value.

use std::ffi::OsString;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use ironpost::{
    append_decision, audit_log, canonical, evaluate, evaluate_with_transport, explain,
    format_explain_pretty, format_mcp_config, load_policy, read_log, serve_stdio, strict_parse,
    validate_policy_summary, CallerError, LogReadError, Policy, SubprocessTransport, Value,
};

const MAIN_USAGE: &str =
    "usage: ironpost [-h] [-V] {check,log,audit,validate,explain,mcp,mcp-config,completions} ...";
const COMPLETIONS_USAGE: &str = "usage: ironpost completions [-h] {bash,zsh,fish,powershell}";
const MCP_USAGE: &str = "usage: ironpost mcp [-h]";
const MCP_CONFIG_USAGE: &str =
    "usage: ironpost mcp-config [-h] [{claude-code,claude-desktop,codex,cursor}]";
const CHECK_USAGE: &str =
    "usage: ironpost check [-h] --policy POLICY --log LOG [--judge COMMAND] [call]";
const LOG_USAGE: &str = "usage: ironpost log [-h] --log LOG";
const AUDIT_USAGE: &str = "usage: ironpost audit [-h] --log LOG --sample SAMPLE";
const VALIDATE_USAGE: &str = "usage: ironpost validate [-h] --policy POLICY";
const EXPLAIN_USAGE: &str =
    "usage: ironpost explain [-h] --policy POLICY [--judge COMMAND] [--pretty] [call]";
const CHECK_HELP: &str = "The judge command is an external program the check command consults for a call the policy refers. It runs through the system shell, so the value may name a program together with its arguments. It receives the request document on its standard input as one canonical line and answers with the reply body on its standard output, under a timeout of thirty seconds the library fixes. With no judge command configured, every referred call is decided on the no transport fallback.";
const AUDIT_HELP: &str = "The audit ranks recorded calls by their recorded scores and decides nothing. It reads the audit log whole and prints one report naming the count of each class of record and the sample of the highest ranked allows the named size asks for.";
const LOG_HELP: &str = "The log command prints the records of one audit log back, one canonical line for each record, after verifying every line as a decision record, and it decides nothing. A log that does not read back whole is refused as corruption naming the line that fails.";
const VALIDATE_HELP: &str = "The validate command strictly parses and validates one policy document and prints a summary with rule counts and authoring warnings without evaluating any call or opening any audit log.";
const EXPLAIN_HELP: &str = "The explain command evaluates one call document against a policy without opening or writing any audit log, reporting the winning stage, normalized fields, matching deny rules, and shadowed permissive rules.";

/// Report one error line on standard error. The write is
/// fallible and its failure is swallowed, because the error
/// stream is the channel of last resort: when it cannot be
/// written, no channel remains to report through, and the exit
/// code the caller returns still stands, where a panic would
/// replace it with a code outside the stated vocabulary.
fn fail(message: &str) {
    use std::io::Write;
    let _ = writeln!(std::io::stderr().lock(), "error: {message}");
}

/// Print one line on stdout and report a failed write to the
/// caller, which turns it into a caller error exit, because a
/// decision that could not be printed was not delivered even
/// when it was appended.
fn print_line(text: &str) -> std::io::Result<()> {
    use std::io::Write;
    let mut stdout = std::io::stdout().lock();
    writeln!(stdout, "{text}")?;
    stdout.flush()
}

/// The canonical line text of one record, the form every
/// command prints. The canonical writer builds a string, so
/// its bytes are UTF-8 by construction and the conversion
/// cannot fail.
fn canonical_line(record: &Value) -> String {
    String::from_utf8(canonical(record)).unwrap()
}

fn arg_error(usage: &str, detail: &str) -> i32 {
    use std::io::Write;
    let mut stderr = std::io::stderr().lock();
    let _ = writeln!(stderr, "{usage}");
    let _ = writeln!(stderr, "ironpost: error: {detail}");
    2
}

/// Print the help text of one subcommand, its usage line
/// and, for the check command, the statement of the judge
/// protocol that stands beside the usage. A failed print is
/// reported to the caller, because help that never arrived
/// was not delivered and must not be answered as success.
fn print_help(command: &str, usage: &str) -> std::io::Result<()> {
    print_line(&format!("{usage}\n"))?;
    if command == "check" {
        print_line(CHECK_HELP)?;
    }
    if command == "audit" {
        print_line(AUDIT_HELP)?;
    }
    if command == "log" {
        print_line(LOG_HELP)?;
    }
    if command == "validate" {
        print_line(VALIDATE_HELP)?;
    }
    if command == "explain" {
        print_line(EXPLAIN_HELP)?;
    }
    Ok(())
}

/// The outcome of a subcommand's help path, exit 0 with no
/// error text when the help printed, and the caller error
/// naming the failed print at exit 2 when it did not.
fn help_outcome(command: &str, usage: &str) -> Result<ParsedArgs, (String, i32)> {
    match print_help(command, usage) {
        Ok(()) => Err((String::new(), 0)),
        Err(_) => Err(("the help text could not be printed".to_string(), 2)),
    }
}

fn now_iso() -> String {
    // A clock reading before the epoch formats as the negative
    // offset it is, as the datetime original does, rather than
    // collapsing onto the epoch.
    let (secs, micros) = match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(now) => (now.as_secs() as i64, now.subsec_micros()),
        Err(error) => {
            let total_micros = (error.duration().as_micros() as i128).saturating_neg();
            (
                total_micros.div_euclid(1_000_000) as i64,
                total_micros.rem_euclid(1_000_000) as u32,
            )
        }
    };
    let days = secs.div_euclid(86_400);
    let day_secs = secs.rem_euclid(86_400);
    let (year, month, day) = civil_from_days(days);
    let mut text = format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}",
        day_secs / 3600,
        (day_secs % 3600) / 60,
        day_secs % 60
    );
    if micros > 0 {
        text.push_str(&format!(".{micros:06}"));
    }
    text.push_str("+00:00");
    text
}

fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let mut year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    if month <= 2 {
        year += 1;
    }
    (year, month as u32, day as u32)
}

/// The call loader's read refusal for a call read from
/// standard input, taking the failure's detail.
fn call_document_cannot_be_read(detail: &dyn std::fmt::Display) -> CallerError {
    CallerError(format!("the call document cannot be read, {detail}"))
}

/// The call loader's read refusal for a call read from a
/// file, taking the path and the failure's detail.
fn call_document_at_cannot_be_read(path: &Path, detail: &dyn std::fmt::Display) -> CallerError {
    CallerError(format!(
        "the call document at {} cannot be read, {detail}",
        path.display()
    ))
}

fn read_call_text(path: &Option<PathBuf>) -> Result<String, CallerError> {
    match path {
        None => {
            let mut bytes = Vec::new();
            match std::io::stdin().lock().read_to_end(&mut bytes) {
                Ok(_) => {}
                Err(exc) => {
                    return Err(call_document_cannot_be_read(&exc));
                }
            }
            match String::from_utf8(bytes) {
                Ok(text) => Ok(text),
                Err(exc) => Err(call_document_cannot_be_read(&exc)),
            }
        }
        Some(path) => {
            let bytes = match std::fs::read(path) {
                Ok(bytes) => bytes,
                Err(exc) => {
                    return Err(call_document_at_cannot_be_read(path, &exc));
                }
            };
            match String::from_utf8(bytes) {
                Ok(text) => Ok(text),
                Err(exc) => Err(call_document_at_cannot_be_read(path, &exc)),
            }
        }
    }
}

/// The policy loader's read refusal, taking the path and
/// the failure's detail.
fn policy_at_cannot_be_read(path: &Path, detail: &dyn std::fmt::Display) -> String {
    format!("the policy at {} cannot be read, {detail}", path.display())
}

/// The loaded policy and a load failure detail, one of them None.
fn load_policy_file(path: &PathBuf) -> (Option<Policy>, Option<String>) {
    let bytes = match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(exc) => {
            return (None, Some(policy_at_cannot_be_read(path, &exc)));
        }
    };
    let text = match String::from_utf8(bytes) {
        Ok(text) => text,
        Err(exc) => {
            return (None, Some(policy_at_cannot_be_read(path, &exc)));
        }
    };
    let document = match strict_parse(&text) {
        Ok(document) => document,
        Err(_) => {
            return (
                None,
                Some(format!(
                    "the policy at {} does not parse as strict JSON",
                    path.display()
                )),
            );
        }
    };
    match load_policy(&document) {
        Ok(policy) => (Some(policy), None),
        Err(exc) => (None, Some(exc.0)),
    }
}

fn check(
    policy_path: PathBuf,
    log_path: PathBuf,
    judge_command: Option<String>,
    call_path: Option<PathBuf>,
) -> i32 {
    let call_text = match read_call_text(&call_path) {
        Ok(text) => text,
        Err(exc) => {
            fail(&exc.0);
            return 2;
        }
    };
    let document: Value = match strict_parse(&call_text) {
        Ok(document) => document,
        Err(_) => {
            fail("the call document does not parse as strict JSON");
            return 2;
        }
    };
    let (policy, policy_error) = load_policy_file(&policy_path);
    let at = now_iso();
    let decision = match &judge_command {
        Some(command) => {
            let transport = SubprocessTransport::new(command);
            evaluate_with_transport(
                policy.as_ref(),
                policy_error.as_deref(),
                &document,
                &at,
                Some(&transport),
            )
        }
        None => evaluate(policy.as_ref(), policy_error.as_deref(), &document, &at),
    };
    if let Err(exc) = append_decision(&log_path, &decision) {
        fail(&format!(
            "the decision could not be appended to the audit log at {}, {}",
            log_path.display(),
            exc.0
        ));
        return 2;
    }
    let line = canonical_line(&decision);
    if print_line(&line).is_err() {
        fail("the decision could not be printed");
        return 2;
    }
    match decision.get("decision").and_then(|v| v.as_str()) {
        Some("allow") | Some("rewrite") => 0,
        _ => 1,
    }
}

/// Refuse a log read in the words both the log command and
/// the audit command print for it, the corruption sentence
/// at exit 1 and the caller's own words at exit 2.
fn log_read_refusal(error: LogReadError) -> i32 {
    match error {
        LogReadError::Corruption(exc) => {
            fail(&format!("the audit log is corrupt at {exc}"));
            1
        }
        LogReadError::Caller(exc) => {
            fail(&exc.0);
            2
        }
    }
}

fn log(log_path: PathBuf) -> i32 {
    match read_log(&log_path) {
        Ok(records) => {
            for record in &records {
                let line = canonical_line(record);
                if print_line(&line).is_err() {
                    fail("the audit log could not be printed");
                    return 2;
                }
            }
            0
        }
        Err(error) => log_read_refusal(error),
    }
}

fn audit(log_path: PathBuf, sample_size: usize) -> i32 {
    match audit_log(&log_path, sample_size) {
        Ok(report) => {
            let line = canonical_line(&report);
            if print_line(&line).is_err() {
                fail("the audit report could not be printed");
                return 2;
            }
            0
        }
        Err(error) => log_read_refusal(error),
    }
}

fn validate_cmd(policy_path: PathBuf) -> i32 {
    let bytes = match std::fs::read(&policy_path) {
        Ok(bytes) => bytes,
        Err(exc) => {
            fail(&policy_at_cannot_be_read(&policy_path, &exc));
            return 2;
        }
    };
    let text = match String::from_utf8(bytes) {
        Ok(text) => text,
        Err(exc) => {
            fail(&policy_at_cannot_be_read(&policy_path, &exc));
            return 2;
        }
    };
    let document = match strict_parse(&text) {
        Ok(doc) => doc,
        Err(_) => {
            fail(&format!(
                "the policy at {} does not parse as strict JSON",
                policy_path.display()
            ));
            return 2;
        }
    };
    match load_policy(&document) {
        Ok(policy) => {
            let summary = validate_policy_summary(&policy);
            let line = canonical_line(&summary);
            if print_line(&line).is_err() {
                fail("the policy summary could not be printed");
                return 2;
            }
            0
        }
        Err(exc) => {
            fail(&exc.0);
            1
        }
    }
}

fn explain_cmd(
    policy_path: PathBuf,
    judge_command: Option<String>,
    pretty: bool,
    call_path: Option<PathBuf>,
) -> i32 {
    let call_text = match read_call_text(&call_path) {
        Ok(text) => text,
        Err(exc) => {
            fail(&exc.0);
            return 2;
        }
    };
    let document: Value = match strict_parse(&call_text) {
        Ok(document) => document,
        Err(_) => {
            fail("the call document does not parse as strict JSON");
            return 2;
        }
    };
    let (policy, policy_error) = load_policy_file(&policy_path);
    let at = now_iso();
    let report = match &judge_command {
        Some(command) => {
            let transport = SubprocessTransport::new(command);
            explain(
                policy.as_ref(),
                policy_error.as_deref(),
                &document,
                &at,
                Some(&transport),
            )
        }
        None => explain(
            policy.as_ref(),
            policy_error.as_deref(),
            &document,
            &at,
            None,
        ),
    };
    let output = if pretty {
        format_explain_pretty(&report)
    } else {
        canonical_line(&report)
    };
    if print_line(&output).is_err() {
        fail("the explanation could not be printed");
        return 2;
    }
    match report
        .get("decision")
        .and_then(|d| d.get("decision"))
        .and_then(|v| v.as_str())
    {
        Some("allow") | Some("rewrite") => 0,
        _ => 1,
    }
}

struct ParsedArgs {
    policy: Option<PathBuf>,
    log: Option<PathBuf>,
    judge: Option<String>,
    sample: Option<usize>,
    call: Option<PathBuf>,
    pretty: bool,
}

/// Split one argument token at its first equals sign, keeping
/// the inline value as the operating system string it arrived
/// as, so a value holding bytes that are not text survives as a
/// path exactly as a value in its own argument does.
#[cfg(unix)]
fn split_inline(token: &OsString) -> (String, Option<OsString>) {
    use std::os::unix::ffi::{OsStrExt, OsStringExt};
    let bytes = token.as_bytes();
    match bytes.iter().position(|byte| *byte == b'=') {
        Some(at) => (
            String::from_utf8_lossy(&bytes[..at]).into_owned(),
            Some(OsString::from_vec(bytes[at + 1..].to_vec())),
        ),
        None => (token.to_string_lossy().into_owned(), None),
    }
}

#[cfg(windows)]
fn split_inline(token: &OsString) -> (String, Option<OsString>) {
    use std::os::windows::ffi::{OsStrExt, OsStringExt};
    let units: Vec<u16> = token.encode_wide().collect();
    match units.iter().position(|unit| *unit == b'=' as u16) {
        Some(at) => (
            OsString::from_wide(&units[..at])
                .to_string_lossy()
                .into_owned(),
            Some(OsString::from_wide(&units[at + 1..])),
        ),
        None => (token.to_string_lossy().into_owned(), None),
    }
}

#[cfg(not(any(unix, windows)))]
fn split_inline(token: &OsString) -> (String, Option<OsString>) {
    let text = token.to_string_lossy().into_owned();
    match text.split_once('=') {
        Some((name, value)) => (name.to_string(), Some(OsString::from(value))),
        None => (text, None),
    }
}

/// The parsers' refusal for a token no option admits,
/// taking the token text.
fn unrecognized_arguments(token: &str) -> String {
    format!("unrecognized arguments: {token}")
}

/// The parsers' refusal for an option whose value does
/// not stand, taking the option.
fn expected_one_argument(option: &str) -> String {
    format!("argument {option}: expected one argument")
}

/// Match one long option name against the known options of a
/// subcommand, accepting an unambiguous prefix as the Python
/// parser accepts it.
fn match_long_option<'a>(
    name_token: &str,
    error_token: &str,
    known: &[&'a str],
) -> Result<&'a str, String> {
    let full = name_token;
    let matches: Vec<&str> = known
        .iter()
        .filter(|option| option.starts_with(full))
        .copied()
        .collect();
    match matches.len() {
        1 => Ok(matches[0]),
        0 => Err(unrecognized_arguments(error_token)),
        _ => Err(format!("ambiguous option: {error_token}")),
    }
}

/// Tell whether a token standing where an option value is
/// expected reads as an option rather than as a value, as the
/// Python parser judges it. The separator reads as an option,
/// and so does every hyphen led token but three: the bare
/// hyphen, which names a path by the standing convention; a
/// token carrying a space, which the Python parser never reads
/// as an option; and a negative number's complete shape in
/// ASCII digits, which the Python parser accepts as a value
/// because no option of this command line looks like a
/// negative number.
fn reads_as_option(text: &str) -> bool {
    if text == "--" {
        return true;
    }
    if !text.starts_with('-') || text == "-" || text.contains(' ') {
        return false;
    }
    !is_negative_number(text)
}

/// Tell whether a hyphen led token is a negative number's
/// complete shape: digits with an optional fractional part,
/// or a decimal point and then digits, in ASCII digits.
fn is_negative_number(text: &str) -> bool {
    let rest = &text[1..];
    let mut parts = rest.splitn(2, '.');
    let whole = parts.next().unwrap_or("");
    let digits = |part: &str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
    match parts.next() {
        None => digits(whole),
        Some(fraction) => digits(fraction) && (whole.is_empty() || digits(whole)),
    }
}

/// Tell whether a hyphen led token standing in option
/// position is read as a positional by the Python parser.
/// An option string there carries no space before any
/// equals sign, the equals form taking its inline value
/// whole, and a negative number's complete shape is a
/// positional because no option of this command line looks
/// like a negative number.
fn reads_as_positional(text: &str) -> bool {
    if is_negative_number(text) {
        return true;
    }
    let head = match text.find('=') {
        Some(at) => &text[..at],
        None => text,
    };
    head.contains(' ')
}

/// The usage text of one subcommand, the text its argument
/// errors print. The parser and the top level error path
/// select it through this one match.
fn usage_of(command: &str) -> &'static str {
    match command {
        "check" => CHECK_USAGE,
        "audit" => AUDIT_USAGE,
        "validate" => VALIDATE_USAGE,
        "explain" => EXPLAIN_USAGE,
        _ => LOG_USAGE,
    }
}

fn parse_subcommand(command: &str, args: &[OsString]) -> Result<ParsedArgs, (String, i32)> {
    let usage = usage_of(command);
    let known: &[&str] = match command {
        "check" => &["--policy", "--log", "--judge", "--help"],
        "audit" => &["--log", "--sample", "--help"],
        "validate" => &["--policy", "--help"],
        "explain" => &["--policy", "--judge", "--pretty", "--help"],
        _ => &["--log", "--help"],
    };
    let mut parsed = ParsedArgs {
        policy: None,
        log: None,
        judge: None,
        sample: None,
        call: None,
        pretty: false,
    };
    let mut positional_only = false;
    let mut index = 0;
    while index < args.len() {
        let token = &args[index];
        let token_text = token.to_string_lossy().into_owned();
        if !positional_only && token_text == "--" {
            positional_only = true;
            index += 1;
            continue;
        }
        if !positional_only && (token_text == "-h" || token_text == "--help") {
            return help_outcome(command, usage);
        }
        if !positional_only && token_text.starts_with("--") && !reads_as_positional(&token_text) {
            let (name_token, inline) = split_inline(token);
            let option = match match_long_option(&name_token, &token_text, known) {
                Ok(option) => option,
                Err(detail) => return Err((detail, 2)),
            };
            if option == "--help" {
                if let Some(value) = &inline {
                    return Err((
                        format!(
                            "argument --help: ignored explicit argument '{}'",
                            value.to_string_lossy()
                        ),
                        2,
                    ));
                }
                return help_outcome(command, usage);
            }
            if option == "--pretty" {
                if let Some(value) = &inline {
                    return Err((
                        format!(
                            "argument --pretty: ignored explicit argument '{}'",
                            value.to_string_lossy()
                        ),
                        2,
                    ));
                }
                parsed.pretty = true;
                index += 1;
                continue;
            }
            let value = match inline {
                Some(value) => PathBuf::from(value),
                None => {
                    index += 1;
                    match args.get(index) {
                        Some(value) => {
                            let value_text = value.to_string_lossy();
                            if reads_as_option(value_text.as_ref()) {
                                return Err((expected_one_argument(option), 2));
                            }
                            PathBuf::from(value)
                        }
                        None => {
                            return Err((expected_one_argument(option), 2));
                        }
                    }
                }
            };
            match option {
                "--policy" => parsed.policy = Some(value),
                "--judge" => parsed.judge = Some(value.to_string_lossy().into_owned()),
                "--sample" => {
                    let text = value.to_string_lossy().into_owned();
                    match text.parse::<usize>() {
                        Ok(0) => {
                            return Err((
                                "argument --sample: the sample size must stand at one or above"
                                    .to_string(),
                                2,
                            ));
                        }
                        Ok(size) => parsed.sample = Some(size),
                        Err(_) => {
                            return Err((
                                format!("argument --sample: unusable count value: {text}"),
                                2,
                            ));
                        }
                    }
                }
                _ => parsed.log = Some(value),
            }
            index += 1;
            continue;
        }
        if !positional_only
            && token_text.starts_with('-')
            && token_text != "-"
            && !reads_as_positional(&token_text)
        {
            return Err((unrecognized_arguments(&token_text), 2));
        }
        if (command == "check" || command == "explain") && parsed.call.is_none() {
            parsed.call = Some(PathBuf::from(token));
        } else {
            return Err((unrecognized_arguments(&token_text), 2));
        }
        index += 1;
    }
    let mut missing: Vec<&str> = Vec::new();
    if (command == "check" || command == "validate" || command == "explain")
        && parsed.policy.is_none()
    {
        missing.push("--policy");
    }
    if (command == "check" || command == "log" || command == "audit") && parsed.log.is_none() {
        missing.push("--log");
    }
    if command == "audit" && parsed.sample.is_none() {
        missing.push("--sample");
    }
    if !missing.is_empty() {
        return Err((
            format!(
                "the following arguments are required: {}",
                missing.join(", ")
            ),
            2,
        ));
    }
    Ok(parsed)
}

fn print_raw(text: &str) -> std::io::Result<()> {
    use std::io::Write;
    let mut stdout = std::io::stdout().lock();
    stdout.write_all(text.as_bytes())?;
    stdout.flush()
}

fn completions_script(shell: &str) -> Option<&'static str> {
    match shell {
        "bash" => Some(
            "_ironpost_completions() {\n    local cur prev\n    cur=\"${COMP_WORDS[COMP_CWORD]}\"\n    prev=\"${COMP_WORDS[COMP_CWORD-1]}\"\n    if [[ ${COMP_CWORD} -eq 1 ]]; then\n        COMPREPLY=( $(compgen -W \"check log audit validate explain mcp mcp-config completions -h --help -V --version\" -- \"${cur}\") )\n        return 0\n    fi\n    if [[ \"${prev}\" == \"completions\" ]]; then\n        COMPREPLY=( $(compgen -W \"bash zsh fish powershell\" -- \"${cur}\") )\n        return 0\n    fi\n    COMPREPLY=( $(compgen -W \"check log audit validate explain mcp mcp-config completions -h --help -V --version\" -- \"${cur}\") )\n}\ncomplete -F _ironpost_completions ironpost\n",
        ),
        "zsh" => Some(
            "#compdef ironpost\n_ironpost() {\n    local -a subcommands\n    subcommands=('check' 'log' 'audit' 'validate' 'explain' 'mcp' 'mcp-config' 'completions')\n    if (( CURRENT == 2 )); then\n        _describe 'command' subcommands\n    elif [[ ${words[2]} == completions ]]; then\n        compadd bash zsh fish powershell\n    else\n        _files\n    fi\n}\ncompdef _ironpost ironpost\n",
        ),
        "fish" => Some(
            "complete -c ironpost -n '__fish_use_subcommand' -a 'check'\ncomplete -c ironpost -n '__fish_use_subcommand' -a 'log'\ncomplete -c ironpost -n '__fish_use_subcommand' -a 'audit'\ncomplete -c ironpost -n '__fish_use_subcommand' -a 'validate'\ncomplete -c ironpost -n '__fish_use_subcommand' -a 'explain'\ncomplete -c ironpost -n '__fish_use_subcommand' -a 'mcp'\ncomplete -c ironpost -n '__fish_use_subcommand' -a 'mcp-config'\ncomplete -c ironpost -n '__fish_use_subcommand' -a 'completions'\ncomplete -c ironpost -n '__fish_seen_subcommand_from completions' -a 'bash zsh fish powershell'\n",
        ),
        "powershell" => Some(
            "Register-ArgumentCompleter -Native -CommandName ironpost -ScriptBlock {\n    param($wordToComplete, $commandAst, $cursorPosition)\n    $items = @('check', 'log', 'audit', 'validate', 'explain', 'mcp', 'mcp-config', 'completions', '-h', '--help', '-V', '--version', 'bash', 'zsh', 'fish', 'powershell')\n    $items | Where-Object { $_ -like \"$wordToComplete*\" } | ForEach-Object {\n        [System.Management.Automation.CompletionResult]::new($_, $_, 'ParameterValue', $_)\n    }\n}\n",
        ),
        _ => None,
    }
}

fn run_mcp(rest: &[OsString]) -> i32 {
    for tok in rest {
        let s = tok.to_string_lossy();
        if s == "-h" || s == "--help" {
            if print_line(MCP_USAGE).is_err() {
                fail("the help text could not be printed");
                return 2;
            }
            return 0;
        }
    }
    if let Some(extra) = rest.first() {
        return arg_error(MCP_USAGE, &unrecognized_arguments(&extra.to_string_lossy()));
    }
    let stdin = std::io::stdin();
    let stdout = std::io::stdout();
    match serve_stdio(stdin.lock(), stdout.lock()) {
        Ok(code) => code,
        Err(detail) => {
            fail(&detail);
            2
        }
    }
}

fn run_mcp_config(rest: &[OsString]) -> i32 {
    for tok in rest {
        let s = tok.to_string_lossy();
        if s == "-h" || s == "--help" {
            if print_line(MCP_CONFIG_USAGE).is_err() {
                fail("the help text could not be printed");
                return 2;
            }
            return 0;
        }
    }
    if rest.len() > 1 {
        return arg_error(
            MCP_CONFIG_USAGE,
            &unrecognized_arguments(&rest[1].to_string_lossy()),
        );
    }
    let client = rest.first().map(|s| s.to_string_lossy().into_owned());
    match format_mcp_config(client.as_deref()) {
        Ok(cfg) => {
            if print_line(&cfg).is_err() {
                fail("the mcp configuration could not be printed");
                return 2;
            }
            0
        }
        Err(detail) => arg_error(MCP_CONFIG_USAGE, &detail),
    }
}

fn run_completions(rest: &[OsString]) -> i32 {
    for tok in rest {
        let s = tok.to_string_lossy();
        if s == "-h" || s == "--help" {
            if print_line(COMPLETIONS_USAGE).is_err() {
                fail("the help text could not be printed");
                return 2;
            }
            return 0;
        }
    }
    if rest.is_empty() {
        return arg_error(
            COMPLETIONS_USAGE,
            "the following arguments are required: shell",
        );
    }
    if rest.len() > 1 {
        return arg_error(
            COMPLETIONS_USAGE,
            &unrecognized_arguments(&rest[1].to_string_lossy()),
        );
    }
    let shell = rest[0].to_string_lossy();
    match completions_script(&shell) {
        Some(script) => {
            if print_raw(script).is_err() {
                fail("the completions text could not be printed");
                return 2;
            }
            0
        }
        None => arg_error(COMPLETIONS_USAGE, &format!("invalid choice: {shell}")),
    }
}

fn run() -> i32 {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let first = match args.first() {
        Some(first) => first.to_string_lossy().into_owned(),
        None => return arg_error(MAIN_USAGE, "the following arguments are required: command"),
    };
    if first == "-h" || first == "--help" {
        if print_line(MAIN_USAGE).is_err() {
            fail("the usage text could not be printed");
            return 2;
        }
        return 0;
    }
    if first == "-V" {
        if let Some(extra) = args.get(1) {
            return arg_error(
                MAIN_USAGE,
                &unrecognized_arguments(&extra.to_string_lossy()),
            );
        }
        if print_line(&format!("ironpost {}", env!("CARGO_PKG_VERSION"))).is_err() {
            fail("the version text could not be printed");
            return 2;
        }
        return 0;
    }
    if first.starts_with("--") && first != "--" && !reads_as_positional(&first) {
        let (name_token, inline) = split_inline(&args[0]);
        if name_token.len() >= 3 && "--version".starts_with(&name_token) {
            if let Some(value) = inline {
                return arg_error(
                    MAIN_USAGE,
                    &format!(
                        "argument --version: ignored explicit argument '{}'",
                        value.to_string_lossy()
                    ),
                );
            }
            if let Some(extra) = args.get(1) {
                return arg_error(
                    MAIN_USAGE,
                    &unrecognized_arguments(&extra.to_string_lossy()),
                );
            }
            if print_line(&format!("ironpost {}", env!("CARGO_PKG_VERSION"))).is_err() {
                fail("the version text could not be printed");
                return 2;
            }
            return 0;
        }
    }
    match first.as_str() {
        "check" | "log" | "audit" | "validate" | "explain" => {
            match parse_subcommand(&first, &args[1..]) {
                Ok(parsed) => {
                    if first == "check" {
                        check(
                            parsed.policy.unwrap(),
                            parsed.log.unwrap(),
                            parsed.judge,
                            parsed.call,
                        )
                    } else if first == "audit" {
                        audit(parsed.log.unwrap(), parsed.sample.unwrap())
                    } else if first == "validate" {
                        validate_cmd(parsed.policy.unwrap())
                    } else if first == "explain" {
                        explain_cmd(
                            parsed.policy.unwrap(),
                            parsed.judge,
                            parsed.pretty,
                            parsed.call,
                        )
                    } else {
                        log(parsed.log.unwrap())
                    }
                }
                Err((detail, code)) => {
                    if detail.is_empty() {
                        code
                    } else {
                        let usage = usage_of(first.as_str());
                        arg_error(usage, &detail)
                    }
                }
            }
        }
        "mcp" => run_mcp(&args[1..]),
        "mcp-config" => run_mcp_config(&args[1..]),
        "completions" => run_completions(&args[1..]),
        _ => arg_error(MAIN_USAGE, &format!("invalid choice: {first}")),
    }
}

fn main() {
    std::process::exit(run());
}
