package com.ricemath.physstats;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.regex.Pattern;

/** Plain Java binding checks. */
public final class BindingTest {
    private BindingTest() {}

    /** Run all checks.
     * @param args unused
     * @throws Exception if a check fails
     */
    public static void main(String[] args) throws Exception {
        Class<?> api = Class.forName("com.ricemath.physstats.PhysStats");
        var functions = Pattern.compile("(rm_physstats_\\w+)\\(([^;]+)\\);")
            .matcher(Files.readString(Path.of("capi/include/ricemath_physstats.h")));
        int count = 0;
        while (functions.find()) {
            String name = camel(functions.group(1).substring("rm_physstats_".length())
                .replaceFirst("_f32$", ""));
            boolean found = java.util.Arrays.stream(api.getDeclaredMethods())
                .anyMatch(m -> m.getName().equals(name));
            if (!found) throw new AssertionError("Missing Java method: " + functions.group(1));
            count++;
        }
        if (count == 0) throw new AssertionError("No header functions checked");
        System.out.println("Java coverage: " + count + " C functions");
    }

    private static String camel(String name) {
        StringBuilder result = new StringBuilder();
        boolean upper = false;
        for (char c : name.toCharArray()) {
            if (c == '_') upper = true;
            else {
                result.append(upper ? Character.toUpperCase(c) : c);
                upper = false;
            }
        }
        return result.toString();
    }
}
