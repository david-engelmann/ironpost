"""The Python face of ironpost, the local tool call gate.

Importing the package loads the native module and re-exports
its whole surface under the package name. The functions are
check and read_log and audit_log, and the provider codec
functions detect_provider and format_provider_request and
normalize_provider_reply, and the package also carries the
model constants DEFAULT_JUDGE_MODEL and JUDGE_MODELS of
obligation PC-35. The function check takes a policy
document and a call document as Python values, an audit log
path, and the instant of the decision as ISO 8601 text, and
it returns the decision as a plain dictionary in the
ironpost-decision/1 shape after the library has appended
that decision to the log. An optional transport keyword on
check hands the library a callable judge transport for
policies whose rules refer calls to a decision model, and a
decision a referral decides is returned in the
ironpost-decision/2 shape, whether the model answered
through the transport or the referral landed on its
fallback with no transport at all. The function read_log
takes an
audit log path and returns its records as a list of plain
dictionaries in log order. The function audit_log takes an
audit log path and a sample size and returns the sampling
report as a plain dictionary in the ironpost-audit/1
shape, and it writes nothing.

The refusals form one family under IronpostError. A
CallerError carries a caller error of the library, in the
class the command line tool answers at exit 2. A
LogAppendError carries the sentence the command line tool
prints when a decision could not be appended to the audit
log. A LogCorruptionError carries the sentence the command
line tool prints when an audit log does not read back whole.

The binding is a thin translation layer over the Rust crate.
The evaluation order, the rule matching, and the audit rules
live in the crate and nowhere else, and no decision is made
in Python.
"""

from ironpost._ironpost import (
    DEFAULT_JUDGE_MODEL,
    JUDGE_MODELS,
    CallerError,
    LogAppendError,
    LogCorruptionError,
    IronpostError,
    audit_log,
    check,
    detect_provider,
    explain,
    format_provider_request,
    normalize_provider_reply,
    read_log,
    validate_policy,
)

__all__ = [
    "CallerError",
    "DEFAULT_JUDGE_MODEL",
    "JUDGE_MODELS",
    "LogAppendError",
    "LogCorruptionError",
    "IronpostError",
    "__version__",
    "audit_log",
    "check",
    "detect_provider",
    "explain",
    "format_provider_request",
    "normalize_provider_reply",
    "read_log",
    "validate_policy",
]

__version__ = "0.4.0"
