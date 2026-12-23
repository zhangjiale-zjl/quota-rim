export type Result<T> = { ok: true; value: T } | { ok: false; error: unknown }

export function result<T>(promise: Promise<T>): Promise<Result<T>> {
  return promise.then<Result<T>, Result<T>>(
    value => ({ ok: true, value }),
    error => ({ ok: false, error }),
  )
}
