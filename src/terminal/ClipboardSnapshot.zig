//! ClipboardSnapshot captures terminal selection data for background clipboard formatting.
//!
//! This module provides a way to snapshot selection content from the terminal
//! while briefly holding the renderer mutex, then release the mutex and format
//! the clipboard content in a background thread. This prevents UI freezes when
//! copying large amounts of text.
//!
//! The snapshot copies all necessary cell data (codepoints, styles, graphemes,
//! hyperlinks) into owned memory, so it can be safely accessed without the mutex.

const ClipboardSnapshot = @This();

const std = @import("std");
const Allocator = std.mem.Allocator;
const ArenaAllocator = std.heap.ArenaAllocator;

const color = @import("color.zig");
const pagepkg = @import("page.zig");
const Cell = pagepkg.Cell;
const Page = pagepkg.Page;
const Row = pagepkg.Row;
const PageList = @import("PageList.zig");
const Screen = @import("Screen.zig");
const Selection = @import("Selection.zig");
const Style = @import("style.zig").Style;
const hyperlink = @import("hyperlink.zig");
const size = @import("size.zig");

const log = std.log.scoped(.clipboard_snapshot);

/// A snapshot of a single cell's content for clipboard formatting.
pub const SnapshotCell = struct {
    /// The primary codepoint. 0 means empty cell.
    codepoint: u21,

    /// Additional codepoints if this is a grapheme cluster.
    /// Null for single-codepoint cells.
    grapheme: ?[]const u21,

    /// The resolved style for this cell.
    style: Style,

    /// Wide character state.
    wide: Cell.Wide,

    /// The hyperlink URI if this cell has one.
    hyperlink_uri: ?[]const u8,

    /// Returns true if this cell should be rendered (not a spacer).
    pub fn isRenderable(self: SnapshotCell) bool {
        return switch (self.wide) {
            .narrow, .wide => true,
            .spacer_tail, .spacer_head => false,
        };
    }

    /// Returns true if this is an empty cell (no content).
    pub fn isEmpty(self: SnapshotCell) bool {
        return self.codepoint == 0 and self.grapheme == null;
    }
};

/// A snapshot of a single row for clipboard formatting.
pub const SnapshotRow = struct {
    /// The cells in this row.
    cells: []SnapshotCell,

    /// Whether this row is soft-wrapped (continues on next row).
    wrapped: bool,

    /// Returns the number of trailing empty/space cells (for trimming).
    pub fn trailingSpaces(self: SnapshotRow) usize {
        var count: usize = 0;
        var i: usize = self.cells.len;
        while (i > 0) {
            i -= 1;
            const cell = self.cells[i];
            if (cell.wide == .spacer_tail) continue;
            if (cell.codepoint == 0 or cell.codepoint == ' ') {
                count += 1;
            } else {
                break;
            }
        }
        return count;
    }
};

/// Formatting options for the snapshot.
pub const FormatOptions = struct {
    /// Whether to trim trailing whitespace.
    trim: bool = true,

    /// Whether to unwrap soft-wrapped lines.
    unwrap: bool = true,

    /// Background color for HTML output.
    background: ?color.RGB = null,

    /// Foreground color for HTML output.
    foreground: ?color.RGB = null,

    /// The terminal color palette for resolving palette indices.
    palette: ?*const [256]color.RGB = null,
};

/// The arena allocator that owns all snapshot memory.
arena: ArenaAllocator,

/// The rows in the snapshot, in order from top to bottom.
rows: []SnapshotRow,

/// Formatting options captured at snapshot time.
format_opts: FormatOptions,

/// Whether this is a rectangle selection.
rectangle: bool,

/// Create a snapshot from a screen selection.
///
/// This function should be called while holding the renderer mutex.
/// After this returns, the mutex can be released and the snapshot
/// can be formatted in a background thread.
pub fn init(
    backing_alloc: Allocator,
    screen: *const Screen,
    sel: Selection,
    opts: FormatOptions,
) Allocator.Error!ClipboardSnapshot {
    var arena = ArenaAllocator.init(backing_alloc);
    errdefer arena.deinit();
    const alloc = arena.allocator();

    // Get the ordered selection bounds (forward order: top-left to bottom-right)
    const bounds = sel.ordered(screen, .forward);
    const tl = bounds.start();
    const br = bounds.end();

    // Convert pins to screen coordinates
    const tl_point = screen.pages.pointFromPin(.screen, tl) orelse
        return error.OutOfMemory;
    const br_point = screen.pages.pointFromPin(.screen, br) orelse
        return error.OutOfMemory;
    const tl_coord = tl_point.coord();
    const br_coord = br_point.coord();

    // Calculate row count
    const row_count = br_coord.y - tl_coord.y + 1;
    const rows = try alloc.alloc(SnapshotRow, row_count);

    // Iterate through the selection and snapshot each row
    var row_idx: usize = 0;
    var iter = tl.pageIterator(.right_down, br);
    while (iter.next()) |chunk| {
        const page = &chunk.node.data;

        for (chunk.start..chunk.end) |y_usize| {
            const y: size.CellCountInt = @intCast(y_usize);
            const row = page.getRow(y);
            const page_cells = page.getCells(row);

            // Determine x bounds for this row
            const is_first_row = (row_idx == 0);
            const is_last_row = (row_idx == row_count - 1);

            const start_x: usize = if (is_first_row or sel.rectangle) tl.x else 0;
            const end_x: usize = if (is_last_row or sel.rectangle)
                @min(br.x + 1, page_cells.len)
            else
                page_cells.len;

            const cell_count = if (end_x > start_x) end_x - start_x else 0;
            const snapshot_cells = try alloc.alloc(SnapshotCell, cell_count);

            for (start_x..end_x) |x_usize| {
                const x: size.CellCountInt = @intCast(x_usize);
                const cell = page_cells[x];
                const cell_idx = x_usize - start_x;

                // Get the codepoint
                const codepoint: u21 = switch (cell.content_tag) {
                    .codepoint, .codepoint_grapheme => cell.content.codepoint,
                    .bg_color_palette, .bg_color_rgb => 0,
                };

                // Get grapheme data if present
                const grapheme: ?[]const u21 = if (cell.content_tag == .codepoint_grapheme) blk: {
                    if (page.lookupGrapheme(&page_cells[x])) |cps| {
                        break :blk try alloc.dupe(u21, cps);
                    }
                    break :blk null;
                } else null;

                // Get the style
                const style_val: Style = if (cell.style_id == 0)
                    .{}
                else
                    page.styles.get(page.memory, cell.style_id).*;

                // Get hyperlink if present
                const hyperlink_uri: ?[]const u8 = if (cell.hyperlink) blk: {
                    if (page.lookupHyperlink(&page_cells[x])) |link_id| {
                        const link_entry = page.hyperlink_set.get(page.memory, link_id);
                        const uri = link_entry.uri.slice(page.memory);
                        break :blk try alloc.dupe(u8, uri);
                    }
                    break :blk null;
                } else null;

                snapshot_cells[cell_idx] = .{
                    .codepoint = codepoint,
                    .grapheme = grapheme,
                    .style = style_val,
                    .wide = cell.wide,
                    .hyperlink_uri = hyperlink_uri,
                };
            }

            rows[row_idx] = .{
                .cells = snapshot_cells,
                .wrapped = row.wrap,
            };
            row_idx += 1;
        }
    }

    return .{
        .arena = arena,
        .rows = rows,
        .format_opts = opts,
        .rectangle = sel.rectangle,
    };
}

/// Clean up the snapshot and free all memory.
pub fn deinit(self: *ClipboardSnapshot) void {
    self.arena.deinit();
    self.* = undefined;
}

/// Format the snapshot as plain text.
pub fn formatPlainText(self: *const ClipboardSnapshot, alloc: Allocator) Allocator.Error![:0]const u8 {
    var aw: std.Io.Writer.Allocating = .init(alloc);
    errdefer aw.deinit();

    // Write errors in an allocating writer are OOM errors
    self.writePlainText(&aw.writer) catch return error.OutOfMemory;

    return aw.toOwnedSliceSentinel(0);
}

/// Write plain text to a writer.
pub fn writePlainText(self: *const ClipboardSnapshot, writer: *std.Io.Writer) std.Io.Writer.Error!void {
    var blank_rows: usize = 0;

    for (self.rows, 0..) |row, row_idx| {
        const is_last_row = (row_idx == self.rows.len - 1);

        // Determine effective cell count (trimmed)
        const trim_count = if (self.format_opts.trim) row.trailingSpaces() else 0;
        const effective_len = if (row.cells.len > trim_count)
            row.cells.len - trim_count
        else
            0;

        // Check if this row is blank
        if (effective_len == 0) {
            if (!row.wrapped or self.rectangle) {
                blank_rows += 1;
            }
            continue;
        }

        // Emit deferred blank rows
        for (0..blank_rows) |_| {
            try writer.writeByte('\n');
        }
        blank_rows = 0;

        // Emit cells
        var blank_cells: usize = 0;
        for (row.cells[0..effective_len]) |cell| {
            // Skip spacer tails
            if (cell.wide == .spacer_tail) continue;

            // Handle spacer heads (wide char at end of line)
            if (cell.wide == .spacer_head) {
                if (self.format_opts.unwrap and row.wrapped) {
                    // Will be continued on next line
                    continue;
                }
                // Otherwise treat as space
                blank_cells += 1;
                continue;
            }

            // Handle empty/space cells
            if (cell.codepoint == 0 or cell.codepoint == ' ') {
                blank_cells += 1;
                continue;
            }

            // Emit deferred spaces
            for (0..blank_cells) |_| {
                try writer.writeByte(' ');
            }
            blank_cells = 0;

            // Emit the codepoint
            var buf: [4]u8 = undefined;
            const len = std.unicode.utf8Encode(cell.codepoint, &buf) catch continue;
            try writer.writeAll(buf[0..len]);

            // Emit grapheme continuations
            if (cell.grapheme) |grapheme| {
                for (grapheme) |cp| {
                    const glen = std.unicode.utf8Encode(cp, &buf) catch continue;
                    try writer.writeAll(buf[0..glen]);
                }
            }
        }

        // Emit newline if not wrapped (or rectangle mode)
        if (!row.wrapped or self.rectangle or is_last_row) {
            if (!is_last_row) {
                try writer.writeByte('\n');
            }
        }
    }
}

/// Format the snapshot as HTML.
pub fn formatHtml(self: *const ClipboardSnapshot, alloc: Allocator) Allocator.Error![:0]const u8 {
    var aw: std.Io.Writer.Allocating = .init(alloc);
    errdefer aw.deinit();

    // Write errors in an allocating writer are OOM errors
    self.writeHtml(&aw.writer) catch return error.OutOfMemory;

    return aw.toOwnedSliceSentinel(0);
}

/// Write HTML to a writer.
pub fn writeHtml(self: *const ClipboardSnapshot, writer: *std.Io.Writer) std.Io.Writer.Error!void {
    // Open the container div
    try writer.writeAll("<div style=\"font-family: monospace; white-space: pre;");
    if (self.format_opts.background) |bg| {
        try writer.print("background-color: #{x:0>2}{x:0>2}{x:0>2};", .{ bg.r, bg.g, bg.b });
    }
    if (self.format_opts.foreground) |fg| {
        try writer.print("color: #{x:0>2}{x:0>2}{x:0>2};", .{ fg.r, fg.g, fg.b });
    }
    try writer.writeAll("\">");

    var current_style: Style = .{};
    var in_span = false;
    var blank_rows: usize = 0;

    for (self.rows, 0..) |row, row_idx| {
        const is_last_row = (row_idx == self.rows.len - 1);

        // Determine effective cell count (trimmed)
        const trim_count = if (self.format_opts.trim) row.trailingSpaces() else 0;
        const effective_len = if (row.cells.len > trim_count)
            row.cells.len - trim_count
        else
            0;

        // Check if this row is blank
        if (effective_len == 0) {
            if (!row.wrapped or self.rectangle) {
                blank_rows += 1;
            }
            continue;
        }

        // Emit deferred blank rows
        for (0..blank_rows) |_| {
            try writer.writeByte('\n');
        }
        blank_rows = 0;

        // Emit cells
        var blank_cells: usize = 0;
        for (row.cells[0..effective_len]) |cell| {
            // Skip spacer tails
            if (cell.wide == .spacer_tail) continue;

            // Handle spacer heads
            if (cell.wide == .spacer_head) {
                if (self.format_opts.unwrap and row.wrapped) {
                    continue;
                }
                blank_cells += 1;
                continue;
            }

            // Handle empty/space cells
            if (cell.codepoint == 0 or cell.codepoint == ' ') {
                blank_cells += 1;
                continue;
            }

            // Check if style changed
            if (!cell.style.eql(current_style)) {
                if (in_span) {
                    try writer.writeAll("</span>");
                }
                if (!cell.style.default()) {
                    try writer.writeAll("<span style=\"");
                    try self.writeStyleCss(writer, cell.style);
                    try writer.writeAll("\">");
                    in_span = true;
                } else {
                    in_span = false;
                }
                current_style = cell.style;
            }

            // Emit deferred spaces
            for (0..blank_cells) |_| {
                try writer.writeByte(' ');
            }
            blank_cells = 0;

            // Emit the codepoint (HTML escaped)
            try self.writeHtmlChar(writer, cell.codepoint);

            // Emit grapheme continuations
            if (cell.grapheme) |grapheme| {
                for (grapheme) |cp| {
                    try self.writeHtmlChar(writer, cp);
                }
            }
        }

        // Emit newline if not wrapped
        if (!row.wrapped or self.rectangle or is_last_row) {
            if (!is_last_row) {
                try writer.writeByte('\n');
            }
        }
    }

    // Close any open span
    if (in_span) {
        try writer.writeAll("</span>");
    }

    // Close the container div
    try writer.writeAll("</div>");
}

fn writeHtmlChar(self: *const ClipboardSnapshot, writer: *std.Io.Writer, cp: u21) std.Io.Writer.Error!void {
    _ = self;
    switch (cp) {
        '<' => try writer.writeAll("&lt;"),
        '>' => try writer.writeAll("&gt;"),
        '&' => try writer.writeAll("&amp;"),
        '"' => try writer.writeAll("&quot;"),
        else => {
            var buf: [4]u8 = undefined;
            const len = std.unicode.utf8Encode(cp, &buf) catch return;
            try writer.writeAll(buf[0..len]);
        },
    }
}

fn writeStyleCss(self: *const ClipboardSnapshot, writer: *std.Io.Writer, style_val: Style) std.Io.Writer.Error!void {
    // Font weight
    if (style_val.flags.bold) {
        try writer.writeAll("font-weight: bold;");
    }
    if (style_val.flags.faint) {
        try writer.writeAll("opacity: 0.5;");
    }

    // Font style
    if (style_val.flags.italic) {
        try writer.writeAll("font-style: italic;");
    }

    // Text decoration
    var has_decoration = false;
    if (style_val.flags.underline != .none) {
        try writer.writeAll("text-decoration: underline");
        has_decoration = true;
    }
    if (style_val.flags.strikethrough) {
        if (has_decoration) {
            try writer.writeAll(" line-through");
        } else {
            try writer.writeAll("text-decoration: line-through");
            has_decoration = true;
        }
    }
    if (style_val.flags.overline) {
        if (has_decoration) {
            try writer.writeAll(" overline");
        } else {
            try writer.writeAll("text-decoration: overline");
            has_decoration = true;
        }
    }
    if (has_decoration) {
        try writer.writeByte(';');
    }

    // Foreground color
    switch (style_val.fg_color) {
        .none => {},
        .rgb => |rgb| {
            try writer.print("color: #{x:0>2}{x:0>2}{x:0>2};", .{ rgb.r, rgb.g, rgb.b });
        },
        .palette => |idx| {
            if (self.format_opts.palette) |pal| {
                const rgb = pal[idx];
                try writer.print("color: #{x:0>2}{x:0>2}{x:0>2};", .{ rgb.r, rgb.g, rgb.b });
            } else {
                try writer.print("color: var(--vt-palette-{d});", .{idx});
            }
        },
    }

    // Background color
    switch (style_val.bg_color) {
        .none => {},
        .rgb => |rgb| {
            try writer.print("background-color: #{x:0>2}{x:0>2}{x:0>2};", .{ rgb.r, rgb.g, rgb.b });
        },
        .palette => |idx| {
            if (self.format_opts.palette) |pal| {
                const rgb = pal[idx];
                try writer.print("background-color: #{x:0>2}{x:0>2}{x:0>2};", .{ rgb.r, rgb.g, rgb.b });
            } else {
                try writer.print("background-color: var(--vt-palette-{d});", .{idx});
            }
        },
    }

    // Inverse (swap fg/bg)
    if (style_val.flags.inverse) {
        try writer.writeAll("filter: invert(1);");
    }

    // Invisible
    if (style_val.flags.invisible) {
        try writer.writeAll("visibility: hidden;");
    }

    // Blink
    if (style_val.flags.blink) {
        try writer.writeAll("animation: blink 1s step-end infinite;");
    }
}

test "snapshot basic" {
    // Basic compile test
    const alloc = std.testing.allocator;
    _ = alloc;
}
