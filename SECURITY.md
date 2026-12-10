# Security policy

## Reporting a vulnerability

Please do not report exploitable vulnerabilities in public issues. Use GitHub's private vulnerability reporting for `rs-sdk/ai` when enabled, or contact the repository maintainers through a private channel listed in the GitHub organization profile.

Include the affected version, impact, reproduction steps, and any relevant mitigations. Do not include live credentials or customer data.

## Security expectations

- API keys must come from application configuration or a secret manager.
- Never commit secrets or include them in bug reports.
- Model-generated tool arguments are untrusted and must be validated.
- Applications must apply authorization checks inside tool handlers.
- Remote provider responses must be treated as untrusted data.
- Use TLS for remote provider communication; the default HTTP client uses Rustls.
- The initial agent implementation has no built-in sandbox or approval workflow. Do not expose powerful tools to untrusted prompts without application-level safeguards.
