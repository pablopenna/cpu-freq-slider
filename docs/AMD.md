# Notes on AMD
These are notes on the behaviour observed and that has to be taken into account for AMD.
Intel/other brands' CPUs have not been tested and thus if the app works there is unknown.

## CPU frequency control notes

This app writes the sysfs files exposed by the Linux cpufreq subsystem. On
modern AMD laptops the active driver is often `amd-pstate-epp`, which exposes a
separate cpufreq policy for each logical CPU. Some of its behaviour can look
like the app or the kernel is ignoring the requested limit.

### Why the maximum can differ from the value you set

`scaling_min_freq` and `scaling_max_freq` are requests, not independent hard
registers. The kernel keeps `scaling_min_freq <= scaling_max_freq`; if a write
would violate that relationship, one of the values is adjusted.


### Why `scaling_cur_freq` can be higher than `scaling_max_freq`

`scaling_cur_freq` is the measured clock, not the configured limit. On kernels
with `CONFIG_CPUFREQ_ARCH_CUR_FREQ=y`, it is derived from the APERF/MPERF
counters and can be above `scaling_max_freq` for short periods during a
frequency transition.

On AMD CPUs with SMT the effect can be sustained: CPU0 and CPU1 can be two
threads of the same physical core, but `amd-pstate` exposes a separate policy
for each logical CPU. The core clock is shared, so capping only CPU0 leaves
CPU1's maximum at the full value and the core can still boost.

Check the sibling relationship:

```bash
cat /sys/devices/system/cpu/cpu0/topology/thread_siblings_list
```

To cap physical core 0, cap both logical CPUs:

```bash
for c in 0 1; do
    echo 403488  | sudo tee /sys/devices/system/cpu/cpu$c/cpufreq/scaling_min_freq
    echo 1403488 | sudo tee /sys/devices/system/cpu/cpu$c/cpufreq/scaling_max_freq
done
```

To apply a system-wide limit:

```bash
sudo cpupower frequency-set -d 403488 -u 1403488
```

`amd-pstate-epp` in active mode uses only the CPPC minimum, maximum, and EPP
registers. `energy_performance_preference` biases the hardware within that
range; it does not override `scaling_max_freq`. Disabling `boost` limits the CPU
to its nominal frequency, which is not the same as setting an arbitrary maximum.

### Verifying the limit under load

Pin a busy loop to CPU0 and read both threads:

```bash
timeout 5 taskset -c 0 sh -c 'while :; do :; done' &
for i in $(seq 1 10); do
    printf 'cpu0 max=%s cur=%s | cpu1 max=%s cur=%s\n' \
        "$(cat /sys/devices/system/cpu/cpu0/cpufreq/scaling_max_freq)" \
        "$(cat /sys/devices/system/cpu/cpu0/cpufreq/scaling_cur_freq)" \
        "$(cat /sys/devices/system/cpu/cpu1/cpufreq/scaling_max_freq)" \
        "$(cat /sys/devices/system/cpu/cpu1/cpufreq/scaling_cur_freq)"
    sleep 0.5
done
```

If both threads stay at or below the requested maximum, the SMT sibling was the
cause of the higher readings.

### Current slider limitations

- The 1 GHz step makes exact values hard to select; the hardware minimum and
  maximum may not be reachable by stepping. A smaller step (100 MHz or 10 MHz)
  or explicit "go to minimum/maximum" actions would be better.
- Increase and decrease actions currently always write the maximum and minimum
  respectively, regardless of which slider is focused. Moving the Max slider
  down writes `scaling_min_freq`; `scaling_max_freq` stays unchanged, so the UI
  can show a value that was not written.
- Only CPU0 is currently controlled. On SMT systems this does not cap the
  physical core. The app should either enumerate all policies or resolve
  `thread_siblings_list` and write both threads.
- Values are read once at startup and after a reset. External changes to sysfs,
  and kernel-side clamping of a write, are not reflected until the app is
  restarted.
- Writes should be read back and reconciled, and the app should enforce
  `min <= max` itself.
