# Security Policy

## Reporting a vulnerability

Email security reports to **security@rumenx.com**. Please do not open a public GitHub issue for an unpublished vulnerability.

Include what you observed, how to reproduce it, and the version you used. You should receive a first reply within two business days.

## Supported versions

| Version | Supported |
| ------- | --------- |
| 0.1.0-beta.1 | Yes |

## What this crate does

`rumenx-geolocation` reads headers the application passes in. It does not trust `X-Forwarded-For`, and it does not contact Cloudflare or a geocoding service.

A country code is only as trustworthy as the header. On a public origin, accept `CF-IPCountry` from Cloudflare's proxy, not from a browser that can set it itself.

Keep dependencies current with `make audit` and the Dependabot pull requests.
