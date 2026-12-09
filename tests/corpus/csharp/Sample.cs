// A sample that tries the corners of C#.
using System;
using System.Collections.Generic;
using static System.Math;

namespace Example.Sample;

/// <summary>A doc comment.</summary>
[Serializable, Obsolete("old")]
public sealed partial class Point<T> : IComparable<Point<T>> where T : struct
{
    private readonly int _x = 0x1F;
    public double Y { get; init; } = 1.5e-3;
    public event EventHandler? Changed;
    public static Point<T> operator +(Point<T> a, Point<T> b) => new() { Y = a.Y + b.Y };

    public async Task<int> RunAsync(string? name = null, params object[] rest)
    {
        var list = new List<string> { "a", @"verbatim \ ""quoted""", $"interp {name ?? "none"} {_x:X2}" };
        char c = '\n', u = 'é';
        decimal m = 1.5m; long l = 10L; uint ui = 1u;
        foreach (var item in list) { if (item is { Length: > 0 } s) continue; }
        await Task.Delay(1).ConfigureAwait(false);
        var q = from x in list where x.Length > 1 select x.ToUpper();
        switch (_x) { case 1: break; default: goto end; }
        end:
        checked { _x++; }
        return name switch { null => -1, _ => name.Length };
    }

    public int CompareTo(Point<T>? other) => _x.CompareTo(other?._x ?? 0);
}

#region Records
public record Person(string Name, int Age);
#endregion
