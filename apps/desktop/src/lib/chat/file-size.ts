// ファイルの大きさを、人が読む字にする（M8・12-25）。

/** `512 B`・`12 KB`・`3.4 MB`。KB は切り上げ、MB は小数 1 桁。 */
export function 大きさの字(バイト: number): string {
  if (バイト < 1024) return `${バイト} B`;
  if (バイト < 1024 * 1024) return `${Math.ceil(バイト / 1024)} KB`;
  return `${(バイト / 1024 / 1024).toFixed(1)} MB`;
}
