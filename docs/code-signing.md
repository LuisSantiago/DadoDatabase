# Code signing policy

**Status: pending application and acceptance.** Current Windows CI previews are not Authenticode-signed. Do not describe them as signed or ask users to disable security protections.

We intend to apply to [SignPath Foundation](https://signpath.org/) for free open-source code signing. If accepted, the planned provider is SignPath.io, with a certificate issued to SignPath Foundation. The following roles are proposed for confirmation by the repository owner: committer, reviewer and signing approver: [LuisSantiago](https://github.com/LuisSantiago). External contributions must be reviewed before signing; enable MFA on GitHub and SignPath, review the [terms](https://signpath.org/terms), and manually approve release signing requests. See [privacy policy](privacy.md).

## Onboarding checklist

1. Review the MIT license and confirm the project details, team roles and MFA.
2. Apply using the official SignPath Foundation application form. Approval is external and not guaranteed.
3. After approval, create or configure the project with GitHub.com as the trusted build system; authorize the repository if requested.
4. Configure an artifact definition that signs the standalone EXE and the embedded application binary inside the MSI, then signs the MSI itself. Upload an unsigned sample in SignPath to generate the definition, restrict product name/version, and exclude third-party binaries from signing. Confirm the nested MSI artifact support with SignPath. Do not sign third-party WebView2 files.
5. Set GitHub Actions variables SIGNPATH_ORGANIZATION_ID, SIGNPATH_PROJECT_SLUG, SIGNPATH_POLICY_SLUG and SIGNPATH_ARTIFACT_SLUG; add secret SIGNPATH_API_TOKEN (submitter only). Never commit the token.
6. Run the manual **Sign Windows preview with SignPath** workflow on main. Approve the request in SignPath. The workflow verifies Authenticode signatures on the EXE, MSI and installed EXE before uploading distribution artifacts.
7. Review and publish the verified files manually. Do not replace an already published installer or its Tauri updater signature. Tauri update signing and Authenticode are separate: updater signatures must cover final signed installer bytes. The preview signing workflow intentionally leaves the updater disabled.

Official integration: https://docs.signpath.io/trusted-build-systems/github
