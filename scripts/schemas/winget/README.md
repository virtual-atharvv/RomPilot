# WinGet manifest JSON schemas (v1.6.0)

Vendored unmodified from the official Microsoft WinGet manifest schema endpoints:

- https://aka.ms/winget-manifest.version.1.6.0.schema.json
- https://aka.ms/winget-manifest.defaultLocale.1.6.0.schema.json
- https://aka.ms/winget-manifest.installer.1.6.0.schema.json

Source repository: <https://github.com/microsoft/winget-pkgs> (MIT License).

`scripts/generate_package_manifests.py` validates its generated WinGet YAML offline
against these schemas during `--self-test` and normal manifest generation.
