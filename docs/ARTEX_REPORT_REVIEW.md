# How to review an ARTEX report in MeshLit Desktop
<!-- meshlit-document-tracking:start -->
Tracking reconciled 2026-11-14: [Plan](../PLAN.md) · [Progress](../PROGRESS.md) · [Document status](DOCUMENTATION_STATUS.md).
Scope: Android/shared reference; desktop ports have separate acceptance. Phase labels in older sections retain their original scope.
<!-- meshlit-document-tracking:end -->

Use this workflow when someone gives you an ARTEX findings export and you want to triage it locally. You can find high-severity entries, inspect the status supplied by the report author and copy a count summary for a meeting without copying finding titles or evidence. Opening a file reads existing results. It does not perform a scan or verify that a finding is genuine.

## Open a report inside MeshLit

| Desktop surface | Open the report |
| --- | --- |
| MeshLit Studio 2.0.53 for Intel Mac | In General Chat or the companion composer, enter `/artex`. Alternatively open the Command Palette and choose **MeshLit: Review ARTEX Findings**. Select a local JSON report. You can also right-click a JSON file in Explorer and choose the review command. |
| Standalone MeshLit Desktop · Windows, Linux and macOS | Select **ARTEX findings**. Drop the file on the review tab, or enter its local path and select **Open report**. |

[Desktop review downloads](https://github.com/sabbirimon/meshlit/releases/tag/desktop-2026.12.16.1) · [Android and earlier Studio preview](https://github.com/sabbirimon/meshlit/releases/tag/companions-2026.12.14)

## Try it with a sample

Save this synthetic example as `sample-findings.json` and open it with either desktop entry point.

```json
{
  "items": [
    {"title": "Certificate inventory needs review", "severity": "medium", "status": "open", "verification_status": "unverified", "summary": "Compare the recorded expiry date with the asset owner's inventory."},
    {"title": "Ownership label corrected", "severity": "info", "status": "closed", "summary": "The inventory now lists the responsible team."}
  ]
}
```

1. Confirm the overview shows two findings. Choose **Medium**, then search for **expiry**. One entry should match.
2. Expand the finding. Read the reported status, verification label and summary. Verification labels reproduce what the exporter recorded.
3. Choose **Copy counts only** to copy totals for the full import, including entries skipped as unreadable. This summary omits filenames, titles, assets and evidence.
4. In Studio, use **Close report** when finished. In the standalone app, choose **Clear**. The reviewer keeps its data in memory. The original file and anything you explicitly copied to the system clipboard remain available.

## File support and troubleshooting

The reader accepts a JSON array, one finding, or an envelope with an `items` or `findings` array. It recognizes `name` and `title`, normalizes severity and displays a summary, with report text or evidence as a fallback. Unknown severities appear under **Unknown**. Mixed exports show the unreadable count. Results are paged in groups of 25.

Choose a regular file up to 2 MiB containing at most 2,000 entries. Split larger exports at finding boundaries. If the command is missing, check the installed Studio version and reload the editor. If filtering hides all entries, choose **All** and clear the search. The viewer keeps the export local. The optional cloud review shares only counts and the built-in reviewer instructions.


## Ask your selected companion to review the totals

Use the standalone desktop build from 16 December. Choose a companion, open **ARTEX findings** and load the sample above.

1. To keep review local, finish the current reply and save any draft you need. Choose **Draft local review in a fresh chat**, read the proposed message and send it to the active model. Load a trusted GGUF in **Settings → Local models** to change reviewers. Switching starts a new conversation.
2. For hosted review, open **Settings → ARTEX cloud reviewer**. Enter an OpenAI-compatible HTTPS chat completions endpoint, model ID and key. Verify the provider host and choose **Send counts for cloud review**. Use **Clear provider** to clear the configuration. Provider settings are held in memory.
3. Compare the advice against the original findings. Counts cannot establish impact or confirm a fix. The configured provider receives the counts even if the reply times out.

The desktop worker budget reserves 1.5 GiB of available memory plus 512 MiB above each additional file size. Two logical threads and 2 GiB of installed RAM per slot set the upper bound of four workers. This is an admission estimate. Loading several workers allows switching between resident models, with one active chat at a time.
