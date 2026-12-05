import { readFile } from "node:fs/promises";

/** One `f64` `R` line of the native results file. */
export interface ResultRow {
  id: number;
  label: string;
  args: number[];
  values: number[];
  status: number;
  field: string;
}

const view = new DataView(new ArrayBuffer(8));

/** Bits of a double as 16 hex digits. */
export function hexBits(x: number): string {
  view.setFloat64(0, x, false);
  return view.getBigUint64(0, false).toString(16).padStart(16, "0");
}

/** A `-` field is none; any other field is comma-separated 16-digit hex bits. */
function numbers(text = "-"): number[] {
  return text === "-"
    ? []
    : text.split(",").map((hex): number => {
        if (!/^[0-9a-f]{16}$/.test(hex)) {
          throw new Error(`bad bits field: ${hex}`);
        }
        view.setBigUint64(0, BigInt(`0x${hex}`), false);
        return view.getFloat64(0, false);
      });
}

/** Read the `f64` `R` lines of the results file; check the `END` line. */
export async function readResults(path: string): Promise<ResultRow[]> {
  const lines = (await readFile(path, "utf8")).trimEnd().split("\n");
  const end = lines.pop() ?? "";
  if (!/^END [0-9]+$/.test(end)) {
    throw new Error(`bad END line: ${end}`);
  }
  const rows: ResultRow[] = [];
  for (const line of lines) {
    const [tag, type, id, label = "", args, values, status, field, ...rest] = line.split("\t");
    if (tag !== "R" || rest.length > 0 || field === undefined) {
      throw new Error(`bad R line: ${line}`);
    }
    if (type === "f64") {
      const row = { id: Number(id), label, args: numbers(args), values: numbers(values) };
      rows.push({ ...row, status: Number(status), field });
    }
  }
  return rows;
}

/** Read a fixture file: `#` lines and the header skipped, tab fields. */
export async function readFixture(path: string): Promise<string[][]> {
  const lines = (await readFile(path, "utf8")).split("\n");
  return lines
    .filter((l) => l !== "" && !l.startsWith("#"))
    .slice(1)
    .map((l) => l.split("\t"));
}
