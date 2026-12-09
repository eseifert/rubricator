// A sample that tries the corners of TypeScript's syntax.
import type { Readable } from "stream";
export * as util from "./util";

declare module "lib" {
  export function f(x: number): string;
}

enum Direction { Up = 1, Down, Left = "L" }

interface Shape<T extends object = {}> {
  readonly name: string;
  area?(): number;
  [key: string]: unknown;
}

type Pair<A, B> = [first: A, second: B] | never;
type Keys = keyof typeof config;
type Ro<T> = { readonly [P in keyof T]-?: T[P] };

abstract class Base implements Shape {
  private static readonly count: number = 0;
  protected constructor(public name: string, private age?: number) {}
  abstract area(): number;
  @decorator() method<T>(this: Base, ...args: T[]): asserts args is T[] {}
}

namespace NS { export const x = 1 as const; }

function isString(value: any): value is string {
  return typeof value === "string" && value satisfies string;
}

let n = <number>someValue, m = someValue as number, o = obj!.prop;
const re = /[a-z]+/u, s = `x ${n + 1}`;
async function* gen(): AsyncGenerator<bigint> { yield 10n; }
