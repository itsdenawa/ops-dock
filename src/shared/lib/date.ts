export function formatDate(value: string) {
  const numericTimestamp = /^-?\d+$/.test(value.trim())
    ? Number(value.trim())
    : null;
  const date =
    numericTimestamp === null
      ? new Date(value)
      : new Date(
          Math.abs(numericTimestamp) < 100_000_000_000
            ? numericTimestamp * 1000
            : numericTimestamp,
        );

  if (Number.isNaN(date.getTime())) {
    return value;
  }

  return new Intl.DateTimeFormat("en", {
    month: "short",
    day: "numeric",
    hour: "2-digit",
    minute: "2-digit",
  }).format(date);
}
