/**
 * Reads the example product file on the front page. It knows only a few of the mistakes that
 * `microshopic check` finds, and uses the same words for them.
 */
export function readProduct(source) {
  const lines = source.split("\n");
  const problem = (line, message, help) => ({ problem: { line, message, help } });
  const end = lines.indexOf("+++", 1);
  if (lines[0].trim() !== "+++" || end < 0) {
    return problem(1, "The settings must be between two lines with +++", "Put +++ above and below them");
  }

  const read = { name: undefined, price: undefined };
  const examples = { name: "Blue mug", price: "24.00" };
  for (let index = 1; index < end; index += 1) {
    const [, key, raw] = /^\s*(\w+)\s*=\s*(.*?)\s*$/.exec(lines[index]) ?? [];
    if (!(key in read)) {
      if (lines[index].trim() === "") continue;
      return problem(index + 1, "This example only has a name and a price", "The documentation lists all the settings");
    }
    const line = index + 1;
    const quotes = raw.split('"').length - 1;
    const text = raw.replaceAll('"', "").trim();
    const fixed = `Write it like this: ${key} = "${text}"`;
    const example = `For example: ${key} = "${examples[key]}"`;
    if (text === "") return problem(line, `The ${key} is empty`, example);
    if (quotes === 0) return problem(line, `The ${key} must be in quotes`, fixed);
    if (quotes === 1) return problem(line, "A quote mark is missing", fixed);
    if (key === "price") {
      if (!/^\d+(\.\d\d)?$/.test(text)) {
        const meant = text.replace(/^[$€£]\s*/, "").replace(/^(\d+),(\d\d)$/, "$1.$2");
        const help = /^\d+(\.\d\d)?$/.test(meant) ? `Write it like this: price = "${meant}"` : example;
        return problem(line, "The price must be a plain number with 2 decimals after a dot", help);
      }
      if (Number(text) === 0) return problem(line, "The price must be more than zero", example);
    }
    read[key] = text;
  }
  for (const key of ["name", "price"]) {
    if (read[key] === undefined) {
      return problem(1, `The ${key} is missing`, `Add a line like this: ${key} = "${examples[key]}"`);
    }
  }
  const description = lines.slice(end + 1).join("\n").trim();
  return { product: { name: read.name, price: Number(read.price).toFixed(2), description } };
}
