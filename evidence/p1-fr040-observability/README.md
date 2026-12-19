# FR-040 closed-read observability

The registered file_closed_read fixture can produce exactly the expected exit 0, stdout 42 and empty stderr when opening the file fails before close or read. The missing-file control reproduced that ambiguity in both modes. This does not establish that the archived run failed to open its file.

| Paired control | Output lines in both modes |
|---|---|
| Missing file | 42 |
| Live handle | false, false, fixture, 42 |
| Closed via alias | false, true, 42 |

The first marker follows successful open. The second queries the original handle immediately before read. Together they distinguish these three paths. Use the marked pair for technical review of FR-040-A/B alongside the [descriptor evidence](../p1-fr040-file-descriptor/README.md). The markers establish the observed state transition and lack of continuation after the closed read. Neither direct printing nor equality of Result values exposed the returned error text. Both probes received SEM003. The Rust API message remains separate evidence.

Run `bash evidence/p1-fr040-observability/verify.sh`. At aa543a9 the [log](verification.log) records 16 matched CLI outcomes and 17 Rust tests, exit 0. The original policy and fixtures are unchanged. The recorded gate remains blocked at exit 2. A technical decision on the required error observable remains open.
