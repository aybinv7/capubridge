const MAX_MESSAGE = 2_000;
const MAX_STACK_LINES = 12;

export interface ErrorText {
  message: string;
  stack?: string;
}

function clip(text: string): string {
  return text.length > MAX_MESSAGE ? `${text.slice(0, MAX_MESSAGE)}…` : text;
}

/** Any thrown value as short text: name and message, and the top of the stack when known. */
export function errorText(error: unknown): ErrorText {
  if (error instanceof Error) {
    const stack = error.stack
      ?.split("\n")
      .slice(1, MAX_STACK_LINES + 1)
      .map((line) => line.trim())
      .join("\n");
    return { message: clip(`${error.name}: ${error.message}`), stack: stack || undefined };
  }
  if (typeof error === "string") return { message: clip(error) };
  try {
    return { message: clip(JSON.stringify(error) ?? String(error)) };
  } catch {
    return { message: clip(String(error)) };
  }
}

/** Text of a toast title or description, or null when it is a rendered node. */
export function plainText(value: unknown): string | null {
  if (typeof value === "string") return value;
  if (typeof value === "number") return String(value);
  return null;
}
