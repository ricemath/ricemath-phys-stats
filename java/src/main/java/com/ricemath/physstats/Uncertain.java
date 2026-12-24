package com.ricemath.physstats;

import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;
import java.util.Set;

/** Calls of the C uncertainty propagation functions and the mapping of their results. */
final class Uncertain {
    private static final int NOTE_NEAR_LIMIT = 1;
    private static final int NOTE_UNAVAILABLE = 2;
    private static final int OUT_SIZE = 24;
    private static final System.Logger LOG = System.getLogger("com.ricemath.physstats");

    private Uncertain() {}

    /** Run one C propagate function.
     * @param name the C function name without prefix and suffix
     * @param counts the integer inputs, in plain order
     * @param inputNames the names of the real inputs, in plain order
     * @param outputNames the output names
     * @param values the nominal values of the real inputs
     * @param stdDevs the standard deviations of the real inputs
     * @param correlation the correlation matrix, or null for identity
     * @return one output per name
     */
    static List<UncertainOutput> run(String name, int[] counts, String[] inputNames, String[] outputNames,
                                     double[] values, double[] stdDevs, double[][] correlation) {
        int n = inputNames.length;
        if (values == null || stdDevs == null || values.length != n || stdDevs.length != n) {
            throw new IllegalArgumentException(name + ": values and stdDevs need " + n + " entries");
        }
        if (correlation != null) {
            if (correlation.length != n) {
                throw new IllegalArgumentException(name + ": correlation needs " + n + " rows");
            }
            for (double[] row : correlation) {
                if (row == null || row.length != n) {
                    throw new IllegalArgumentException(name + ": correlation needs " + n + " columns");
                }
            }
        }
        int m = outputNames.length;
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment value = arena.allocateFrom(Native.D, values);
            MemorySegment sd = arena.allocateFrom(Native.D, stdDevs);
            MemorySegment corr = MemorySegment.NULL;
            if (correlation != null) {
                corr = arena.allocate(Native.D, (long) n * n);
                for (int i = 0; i < n; i++) {
                    for (int j = 0; j < n; j++) corr.setAtIndex(Native.D, (long) i * n + j, correlation[i][j]);
                }
            }
            MemorySegment out = arena.allocate((long) OUT_SIZE * m, 8);
            MemorySegment grad = arena.allocate(Native.D, (long) m * n);
            MemorySegment detail = arena.allocate(208, 8);
            var layouts = new java.lang.foreign.MemoryLayout[counts.length + 6];
            Object[] args = new Object[counts.length + 6];
            for (int i = 0; i < counts.length; i++) {
                layouts[i] = Native.I;
                args[i] = counts[i];
            }
            int k = counts.length;
            for (int i = 0; i < 6; i++) layouts[k + i] = ValueLayout.ADDRESS;
            args[k] = value;
            args[k + 1] = sd;
            args[k + 2] = corr;
            args[k + 3] = out;
            args[k + 4] = grad;
            args[k + 5] = detail;
            int code = (int) Native.invoke("rm_phys_stats_" + name + "_propagate",
                FunctionDescriptor.of(Native.I, layouts), args);
            Native.check(code, detail);
            return decode(out, grad, inputNames, outputNames);
        }
    }

    private static List<UncertainOutput> decode(MemorySegment out, MemorySegment grad, String[] inputNames,
                                                String[] outputNames) {
        int n = inputNames.length;
        var result = new ArrayList<UncertainOutput>();
        Set<Integer> logged = new HashSet<>();
        for (int row = 0; row < outputNames.length; row++) {
            long at = (long) row * OUT_SIZE;
            int note = out.get(Native.I, at + 16);
            int kind = note & 255;
            if (kind == NOTE_UNAVAILABLE) {
                String reason = Native.string("rm_phys_stats_note_text", note);
                result.add(UncertainOutput.unavailable(outputNames[row], reason));
                continue;
            }
            double[] gradient = new double[n];
            for (int i = 0; i < n; i++) gradient[i] = grad.getAtIndex(Native.D, (long) row * n + i);
            var warnings = new ArrayList<UncertainResult.Warning>();
            int position = note >> 8;
            if (kind == NOTE_NEAR_LIMIT && position >= 1 && position <= n) {
                String input = inputNames[position - 1];
                warnings.add(new UncertainResult.Warning(UncertainResult.Warning.Kind.NEAR_LIMIT, input));
                if (logged.add(position)) {
                    LOG.log(System.Logger.Level.WARNING, "near_limit: the two-standard-deviation interval of "
                        + input + " leaves its range or reaches a corner; the result is complete");
                }
            }
            result.add(UncertainOutput.available(outputNames[row], new UncertainResult(
                out.get(Native.D, at), out.get(Native.D, at + 8), gradient, warnings)));
        }
        return result;
    }
}
