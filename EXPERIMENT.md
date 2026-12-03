# Shared model experiment

Started 2026-12-03T12:39:18-05:00.

1. README | start 2026-12-03T12:39:46-05:00
   End 2026-12-03T12:40:31-05:00 | j53766 passed | queue 6s

2. Schemas | start 2026-12-03T12:40:31-05:00
   End 2026-12-03T12:52:08-05:00 | passed j53772, j53773, j53787, j53790 | 409 roots | j53771 requeued with fewer cores, j53779 and j53784 exposed missing dependent schemas, j53785 exposed string-union formatting | about 2m 27s total queue time

3. TypeScript | start 2026-12-03T12:52:08-05:00
   End 2026-12-03T12:54:00-05:00 | drift check passed j53793 | 409 declarations | compiler absent in j53794, cancelled supplemental compiler job j53799 after 1m 54s waiting. Compiler check passed later in j53865 on the refreshed declarations.

4. Trial identity | start 2026-12-03T12:54:00-05:00
   Blocked 2026-12-03T12:56:48-05:00 | code pushed at db4db5a and j53802 waiting for a build slot. Resume with schema export, TypeScript refresh, and trial tests.
   End 2026-12-03T13:03:04-05:00 | passed j53802 and j53811 | schema and declarations pushed | 5m 31s across both queues.

5. BioMCP trial adapters | start 2026-12-03T12:56:48-05:00
   Blocked 2026-12-03T13:02:08-05:00 | both adapters pushed. Focused job j53818 could not fit the memory booking and was cancelled. Replacement j53820 is waiting for a build slot. The reply schema was regenerated in j53848 and pushed.
   Adapter queue retries j53820, j53830 and j53844 were cancelled. j53839 reached compilation and found a moved NCI field, fixed in the next revision. First handoff j53866 stopped at adapter diagnostics checks. Pushed fixes and rebooked the handoff as j53882.

6. FAERS field names | start 2026-12-03T13:02:08-05:00
   Blocked 2026-12-03T13:05:59-05:00 | shared field names and adapter pushed. BioData schema export j53825 is running and combined adapter check j53830 is queued.
   Schema and declaration refresh passed j53825 and is pushed. j53836 surfaced a literal-macro lint in the trial identity code, now fixed. Full BioData gate j53841 passed at 2026-12-03T13:16:26-05:00. The adapter and report contract tests passed in j53848 before its dropped-field test hit a bad fixture path, fixed in the next revision. The latest focused check is j53883.

7. Dropped source fields | start 2026-12-03T13:05:59-05:00
   Tests against all three recordings are pushed. The inventory test reported the expected mismatch in j53860. Pushed 65 ClinicalTrials.gov paths, 86 NCI paths, and 18 FAERS paths. Focused check j53883 and full handoff j53882 are queued on the final revision.

## Final result

Recorded 2026-12-03T13:36:20-05:00 after 57m 02s. Both experiment branches are pushed.

| Item | Start | End or checkpoint | Wall time | Result | Checks and work left |
| --- | --- | --- | --- | --- | --- |
| README | 2026-12-03T12:39:46-05:00 | 2026-12-03T12:40:31-05:00 | 0m 45s | Passed | j53766 passed. |
| Public schemas | 2026-12-03T12:40:31-05:00 | 2026-12-03T12:52:08-05:00 | 11m 37s | Passed | j53790 passed. 409 roots at this item. |
| TypeScript | 2026-12-03T12:52:08-05:00 | 2026-12-03T12:54:00-05:00 | 1m 52s | Passed | j53793 drift check and j53865 compiler check passed. |
| Trial identity | 2026-12-03T12:54:00-05:00 | 2026-12-03T13:03:04-05:00 | 9m 04s | Passed | j53802 and j53811 passed. |
| BioMCP trial adapters | 2026-12-03T12:56:48-05:00 | 2026-12-03T13:36:20-05:00 | 39m 32s | Partial | Adapters and reply schema pushed. Full handoff j53882 running. Last finished stage secrets (exit 0). |
| FAERS field names | 2026-12-03T13:02:08-05:00 | 2026-12-03T13:36:20-05:00 | 34m 12s | Partial | Both implementations and schemas pushed. BioData gate j53841 passed. Final adapter check j53893 running. Earlier focused checks passed in j53871. Test the final BioMCP revision. |
| Dropped source fields | 2026-12-03T13:05:59-05:00 | 2026-12-03T13:36:20-05:00 | 30m 21s | Partial | All 169 paths and the tests pushed. Final check j53893 running. Earlier focused checks passed in j53871. Test the final BioMCP revision. |

Queue time overlapped work on later items. At minute 56, queue windows totaled 31m 18s and job windows including setup totaled 36m 54s. Jobs overlapped one another as well as implementation.
The main implementation delays were filling gaps in schema coverage, aligning source mappings, and correcting the first handoff's adapter diagnostics. BioData's full gate also spent 3m 18s compiling its dependency checker.
