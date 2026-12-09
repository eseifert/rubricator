//! A sample that tries the corners of Zig's syntax.
const std = @import("std");
const builtin = @import("builtin");

/// A point with a doc comment.
pub const Point = struct {
    x: i32 = 0,
    y: f64 = 1.5e-3,

    pub fn len(self: *const Point) f64 {
        return @sqrt(@as(f64, @floatFromInt(self.x * self.x)) + self.y * self.y);
    }
};

const Color = enum(u8) { red, green = 0x2, blue = 0o7 };
const Value = union(enum) { int: i64, none: void };

fn fail() !void {
    return error.Oops;
}

pub fn main() anyerror!void {
    var list = std.ArrayList(u8).init(std.heap.page_allocator);
    defer list.deinit();
    errdefer |err| std.log.err("{}", .{err});
    const s = "tab\t\"q\" \u{e9}";
    const c = 'x';
    const ml =
        \\multi-line
        \\string
    ;
    var i: usize = 0b1010;
    while (i < 10) : (i += 1) {
        if (i % 2 == 0) continue else break;
    }
    for (s, 0..) |ch, idx| {
        _ = ch;
        _ = idx;
    }
    const opt: ?u32 = null;
    const v = opt orelse 1_000;
    try fail() catch |e| switch (e) {
        error.Oops => unreachable,
    };
    comptime {
        std.debug.assert(true);
    }
    _ = .{ c, ml, v, &list, builtin.os.tag };
}

test "addition" {
    try std.testing.expect(1 + 1 == 2);
}
