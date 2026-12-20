# Frame timing · r170 isolated maintenance

The archived control and fresh control used the r170 DLL `56c6006f7dd2`. Both candidate passes used `dd9714533316`. In the disposable 2.50 simulator lab, the 557-file overlay changed only the DLL. One comparison reuses an earlier control. The follow-up starts fresh game processes in on/off order for each build. All comparisons use the same save and workload definitions. These are short local observations.

For each named case, filter the simulator frame timestamps by the recording's start and end counters. Divide consecutive deltas by the Windows performance counter frequency. Take the median and sorted sample at floor(N × 0.99). Memory and handle peaks are process samples in the same window. See `stabilize170/metrics.py`, `metrics.json` and the corresponding run directories for p95, exact timings, start/end snapshots and hit traces. FG denotes frame generation. The recorder measures simulator frame submissions, not physical display timing, GPU work or latency.

| Workload | FG | Pass | Build | Intervals | Median ms | p99 ms | >50 ms | Peak private MiB | Peak handles | Hits |
|---|---|---|---|---:|---:|---:|---:|---:|---:|---:|
| durable158 | off | 1 | r170 | 3503 | 11.11 | 13.30 | 0 | 18014 | 3080 | 36/36 |
| durable158 | off | 1 | isolated | 3571 | 11.12 | 13.93 | 0 | 17983 | 3089 | 36/36 |
| durable158 | off | 2 | r170 | 3495 | 11.12 | 13.84 | 0 | 18109 | 3081 | 36/36 |
| durable158 | off | 2 | isolated | 3490 | 11.11 | 13.79 | 0 | 17866 | 3094 | 36/36 |
| fixed | off | 1 | r170 | 4651 | 11.11 | 13.51 | 0 | 17947 | 3096 | 25/26 |
| fixed | off | 1 | isolated | 4662 | 11.11 | 14.30 | 0 | 18355 | 3119 | 24/26 |
| fixed | off | 2 | r170 | 4650 | 11.11 | 13.94 | 0 | 17759 | 3092 | 26/26 |
| fixed | off | 2 | isolated | 4665 | 11.11 | 13.63 | 0 | 17757 | 3125 | 26/26 |
| durable158 | on | 1 | r170 | 3538 | 11.09 | 12.34 | 0 | 18569 | 3254 | 36/36 |
| durable158 | on | 1 | isolated | 3513 | 11.10 | 12.35 | 2 | 18531 | 3242 | 36/36 |
| durable158 | on | 2 | r170 | 3535 | 11.10 | 12.62 | 0 | 18593 | 3253 | 36/36 |
| durable158 | on | 2 | isolated | 3515 | 11.12 | 12.76 | 0 | 18626 | 3250 | 36/36 |
| fixed | on | 1 | r170 | 4706 | 11.11 | 12.40 | 0 | 18411 | 3263 | 26/26 |
| fixed | on | 1 | isolated | 4684 | 11.10 | 12.43 | 3 | 18530 | 3254 | 26/26 |
| fixed | on | 2 | r170 | 4678 | 11.11 | 12.59 | 0 | 18405 | 3263 | 26/26 |
| fixed | on | 2 | isolated | 4724 | 11.10 | 12.70 | 0 | 18458 | 3258 | 26/26 |

Both first-pass FG-off fixed sequences missed normal-speed strikes. The control missed one and the candidate missed two. Both passed the fresh replay. Five candidate FG-on intervals over 50 ms in pass one did not repeat. Preserve those observations. A failed contact test still contributes frame data. Do not attribute isolated long intervals to a code change or infer a speedup from this sample.

Future changes to contact ordering, repeated locking, mirror synchronization or frame pacing need a longer alternating comparison. Record controller sample gaps, contact acceptance, per-frame CPU/GPU timings and steady-state handle counts. Correlate spikes with resource ownership and actual display timing on the target headset. The current observations cannot rule out a slow leak or prove real-world smoothness.
