/**
 * **ファイルの大きさを人が読む形にする**（0.1.71・メールの添付）。
 * 1,024 を 1 KB とする（OS のファイルの一覧と同じ数え方）。KB は整数、MB は小数 1 桁。
 */
export function 大きさを言う(バイト: number): string {
  if (バイト < 1024) return `${バイト} B`;
  if (バイト < 1024 * 1024) return `${Math.round(バイト / 1024)} KB`;
  return `${(バイト / (1024 * 1024)).toFixed(1)} MB`;
}
