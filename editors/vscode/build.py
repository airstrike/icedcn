#!/usr/bin/env python3
# Builds both color themes from the browser's snippet themes:
#   python3 editors/vscode/build.py
import json, math, os, sys
here = os.path.dirname(os.path.abspath(__file__))
snippets = os.path.join(here, "..", "..", "examples", "browser", "themes")

# Token colors as the snippet highlighter resolves them from each snippet
# theme, and the icedcn surfaces from core/src/design.rs (OKLCH grays).
MODES = {
    "dark": dict(
        source="icedcn-dark.json",
        comment="#6a737d",
        keyword="#b8bfc6",
        red="#f97583",        # mut
        self_="#f97583",      # self
        constant="#79b8ff",   # consts, statics, booleans, chars, escapes
        number="#ffab70",
        parameter="#ffab70",
        typ="#ffffff",        # types, variants, lifetimes, labels
        function="#9ecbff",
        macro="#b392f0",      # macros and attributes
        namespace="#488fe1",
        symbol="#a8dcf0",     # symbol operators, ->, &, lifetime quote
        bracket="#a8dcf0",
        punct="#959da5",      # , . : :: ;
        string="#85e89d",
        regexp="#dbedff",
        variable="#ece4d8",   # locals, fields (Coconut)
        invalid="#fdaeb7",
        added="#85e89d",
        deleted="#f97583",
        warning="#ffea7f",
        attention="#ffab70",  # warning icons, conflicts
        background="#0a0a0a", # 0.145
        code="#161616",       # 0.200, code panel
        card="#171717",       # 0.205
        search="#171717",     # header search: card in dark
        muted="#262626",      # 0.269
        accent="#404040",     # 0.371
        ring="#737373",       # 0.556
        muted_fg="#a1a1a1",   # 0.708, code panel text
        primary="#e5e5e5",    # 0.922
        on_primary="#171717",
        fg="#fafafa",         # 0.985
        border="#ffffff1a",
        overlay="#ffffff",
        selection="#e5e5e526",  # primary at 15%, Theme::selection in dark
        terminal="#161616",
        debugging="#82181a",
    ),
    "light": dict(
        source="icedcn-dark.json",
        background="#ededed", # 0.945: dark's 0.055 step below the editor, mirrored
        code="#ffffff",       # 1.0, editor
        card="#ffffff",       # 1.0
        search="#ffffff",
        raised="#d4d4d4",     # 0.87: selected rows and activity bar item, darker than the chrome
        muted="#e5e5e5",      # 0.922
        accent="#d4d4d4",     # 0.87
        ring="#a1a1a1",       # 0.708
        muted_fg="#737373",   # 0.556
        primary="#171717",    # 0.205
        on_primary="#fafafa",
        fg="#0a0a0a",         # 0.145
        border="#0000001a",
        overlay="#000000",
        selection="#1717174d",  # primary at 30%, Theme::selection in light
        terminal="#ededed",   # the panel
    ),
}
MODES["dark"]["raised"] = MODES["dark"]["muted"]


# icedcn light is derived from icedcn dark: every color keeps its OKLCH hue and
# chroma, and takes the lightness whose APCA contrast on the light editor
# matches the dark color's on the dark editor. WCAG ratios would push the light
# colors to near black; APCA weighs dark-on-light and light-on-dark apart.
def srgb(h):
    h = h.lstrip("#")
    return [int(h[i:i + 2], 16) / 255 for i in (0, 2, 4)]


def linear(c):
    return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4


def encode(c):
    return 12.92 * c if c <= 0.0031308 else 1.055 * c ** (1 / 2.4) - 0.055


def oklch(h):
    r, g, b = map(linear, srgb(h))
    l = (0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b) ** (1 / 3)
    m = (0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b) ** (1 / 3)
    s = (0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b) ** (1 / 3)
    a = 1.9779984951 * l - 2.4285922050 * m + 0.4505937099 * s
    b = 0.0259040371 * l + 0.7827717662 * m - 0.8086757660 * s
    return 0.2104542553 * l + 0.7936177850 * m - 0.0040720468 * s, math.hypot(a, b), math.atan2(b, a)


def from_oklch(L, C, H):
    while True:
        a, b = C * math.cos(H), C * math.sin(H)
        l = (L + 0.3963377774 * a + 0.2158037573 * b) ** 3
        m = (L - 0.1055613458 * a - 0.0638541728 * b) ** 3
        s = (L - 0.0894841775 * a - 1.2914855480 * b) ** 3
        rgb = [4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s,
               -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s,
               -0.0041960863 * l - 0.7034186147 * m + 1.7076147010 * s]
        if all(-1e-4 <= c <= 1 + 1e-4 for c in rgb) or C < 1e-4:
            return "#" + "".join("%02x" % round(max(0, min(1, encode(max(0, c)))) * 255) for c in rgb)
        C *= 0.97  # out of sRGB: give up chroma, keep hue and lightness


# APCA-W3 0.0.98G.
def apca(text, bg):
    def y(h):
        r, g, b = srgb(h)
        v = 0.2126729 * r ** 2.4 + 0.7151522 * g ** 2.4 + 0.0721750 * b ** 2.4
        return v + (0.022 - v) ** 1.414 if v < 0.022 else v
    t, b = y(text), y(bg)
    if b > t:
        s = (b ** 0.56 - t ** 0.57) * 1.14
        return 0 if s < 0.1 else (s - 0.027) * 100
    s = (b ** 0.65 - t ** 0.62) * 1.14
    return 0 if s > -0.1 else -(s + 0.027) * 100


def lighten(h, floor=0, bg="code", cap=200, turn=0):
    alpha = h[7:]
    target = min(max(apca(h[:7], MODES["dark"]["code"]), floor), cap)
    _, C, H = oklch(h[:7])
    H += math.radians(turn)
    lo, hi = 0.0, 1.0
    for _ in range(40):
        mid = (lo + hi) / 2
        if apca(from_oklch(mid, C, H), MODES["light"][bg]) > target:
            lo = mid
        else:
            hi = mid
    return from_oklch(lo, C, H) + alpha


DERIVED = ["comment", "keyword", "red", "self_", "constant", "number", "parameter", "typ",
           "function", "macro", "namespace", "symbol", "bracket", "punct", "string", "regexp",
           "variable", "invalid", "added", "deleted", "warning", "attention", "debugging"]
MODES["light"].update({k: lighten(MODES["dark"][k]) for k in DERIVED})

# The light terminal sits on the panel. Saturated colors that read on black
# wash out on a light gray at the same APCA contrast, so its text gets APCA's
# Lc 60 floor for readable text (75 for plain output), and colors stop at
# Lc 75 so yellow stays yellow. Black and white stay ink and paper, so they
# trade places first.
SWAP = {"Black": "White", "White": "Black", "BrightBlack": "BrightWhite", "BrightWhite": "BrightBlack"}


def light_ansi(colors):
    out = {}
    for key in colors:
        name = key[len("terminal.ansi"):]
        source = colors["terminal.ansi" + SWAP.get(name, name)]
        if name in ("Black", "BrightBlack"):
            out[key] = lighten(source, 60, "background")
        elif name in ("White", "BrightWhite"):
            out[key] = lighten(source, 0, "background")
        else:
            # A cyan darkened at the same hue reads as teal (Bezold-Brücke),
            # so it turns toward blue, where darker cyans sit.
            turn = 20 if name.endswith("Cyan") else 0
            out[key] = lighten(source, 60, "background", 75, turn)
    return out


def recolor(rule):
    settings = {k: lighten(v) if k in ("foreground", "background") else v
                for k, v in rule["settings"].items()}
    return {**rule, "settings": settings}


def build(mode, out):
    m = MODES[mode]
    src = json.load(open(os.path.join(snippets, m["source"])))
    ansi = {k: v for k, v in src["colors"].items() if k.startswith("terminal.ansi")}
    editor_fg = terminal_fg = MODES["dark"]["muted_fg"]
    if mode == "light":
        src["tokenColors"] = [recolor(rule) for rule in src["tokenColors"]]
        ansi = light_ansi(ansi)
        terminal_fg = lighten(editor_fg, 75, "background")
        editor_fg = lighten(editor_fg)
    globals().update(m)
    tint = lambda a: overlay + a
    colors = {
        "foreground": muted_fg,
        "descriptionForeground": muted_fg,
        "disabledForeground": ring,
        "errorForeground": red,
        "focusBorder": ring,
        "contrastBorder": "#00000000",
        "icon.foreground": muted_fg,
        "selection.background": selection,
        "widget.border": border,
        "widget.shadow": "#00000080",
        "sash.hoverBorder": ring,
        "textLink.foreground": constant,
        "textLink.activeForeground": function,
        "textPreformat.foreground": fg,
        "textPreformat.background": muted,
        "textCodeBlock.background": code,
        "textBlockQuote.background": card,
        "textBlockQuote.border": accent,
        "textSeparator.foreground": accent,

        "titleBar.activeBackground": background,
        "titleBar.activeForeground": fg,
        "titleBar.inactiveBackground": background,
        "titleBar.inactiveForeground": ring,
        "titleBar.border": border,
        # The header's search button: card fill, no border, half alpha on hover.
        "commandCenter.background": search,
        "commandCenter.foreground": fg,
        "commandCenter.activeBackground": search + "80",
        "commandCenter.activeForeground": fg,
        "commandCenter.inactiveForeground": ring,
        "commandCenter.border": "#00000000",
        "commandCenter.activeBorder": "#00000000",
        "commandCenter.inactiveBorder": "#00000000",
        "activityBar.background": background,
        "activityBar.foreground": fg,
        "activityBar.inactiveForeground": ring,
        "activityBar.activeBorder": fg,
        "activityBar.activeBackground": raised,
        "modernActivityBarItem.activeBackground": raised,
        "activityBar.border": "#00000000",
        # VS Code's modern UI outlines the activity bar, sidebar and editor
        # with these, defaulting to surface.border.
        "surface.border": "#00000000",
        "modernActivityBar.border": "#00000000",
        "modernSideBar.border": "#00000000",
        "modernPanel.border": "#00000000",
        "sideBarTitle.connectedTabsBorder": "#00000000",
        "editor.border": "#00000000",
        "activityBarBadge.background": primary,
        "activityBarBadge.foreground": on_primary,
        "badge.background": muted,
        "badge.foreground": fg,
        "sideBar.background": background,
        "sideBar.foreground": muted_fg,
        "sideBar.border": border,
        "sideBarTitle.foreground": fg,
        "sideBarSectionHeader.background": background,
        "sideBarSectionHeader.foreground": fg,
        "sideBarSectionHeader.border": border,
        "statusBar.background": background,
        "statusBar.foreground": muted_fg,
        "statusBar.border": border,
        "statusBar.noFolderBackground": background,
        "statusBar.debuggingBackground": debugging,
        "statusBar.debuggingForeground": fg,
        "statusBarItem.hoverBackground": muted,
        "statusBarItem.remoteBackground": background,
        "statusBarItem.remoteForeground": fg,
        "statusBarItem.prominentBackground": muted,
        "statusBarItem.warningForeground": "#000000",
        "statusBarItem.warningHoverForeground": "#000000",

        "editorGroup.border": border,
        "editorGroupHeader.tabsBackground": background,
        "editorGroupHeader.tabsBorder": "#00000000",
        "editorGroupHeader.border": "#00000000",
        "tab.activeBackground": code,
        "tab.activeForeground": fg,
        "tab.activeBorder": code,
        "tab.activeBorderTop": fg,
        "tab.inactiveBackground": background,
        "tab.inactiveForeground": ring,
        "tab.hoverBackground": code,
        "tab.border": "#00000000",
        "tab.unfocusedActiveBorder": code,
        "tab.unfocusedActiveBorderTop": accent,
        "tab.unfocusedHoverBackground": code,
        "breadcrumb.foreground": ring,
        "breadcrumb.focusForeground": fg,
        "breadcrumb.activeSelectionForeground": fg,
        "breadcrumbPicker.background": card,

        "editor.background": code,
        "editor.foreground": editor_fg,
        "editorCursor.foreground": fg,
        "editor.selectionBackground": selection,
        "editor.inactiveSelectionBackground": primary + "14",
        "editor.selectionHighlightBackground": primary + "14",
        "editor.wordHighlightBackground": primary + "14",
        "editor.wordHighlightStrongBackground": primary + "1f",
        "editor.findMatchBackground": "#ffd33d44",
        "editor.findMatchHighlightBackground": "#ffd33d22",
        "editor.lineHighlightBackground": tint("08"),
        "editor.lineHighlightBorder": "#00000000",
        "editor.linkedEditingBackground": primary + "14",
        "editor.foldBackground": tint("08"),
        "editor.stackFrameHighlightBackground": "#c6902625",
        "editor.focusedStackFrameHighlightBackground": "#2b6a3033",
        "editorLineNumber.foreground": accent,
        "editorLineNumber.activeForeground": muted_fg,
        "editorIndentGuide.background1": muted,
        "editorIndentGuide.activeBackground1": accent,
        "editorWhitespace.foreground": accent,
        "editorRuler.foreground": muted,
        "editorBracketMatch.background": bracket + "33",
        "editorBracketMatch.border": "#00000000",
        "editorBracketHighlight.unexpectedBracket.foreground": invalid,
        "editorOverviewRuler.border": border,
        "editorError.foreground": red,
        "editorWarning.foreground": warning,
        "editorInfo.foreground": constant,
        "editorHint.foreground": muted_fg,
        "editorInlayHint.foreground": ring,
        "editorInlayHint.background": "#00000000",
        "editorCodeLens.foreground": ring,
        "editorGutter.addedBackground": added,
        "editorGutter.modifiedBackground": constant,
        "editorGutter.deletedBackground": deleted,
        "editorWidget.background": card,
        "editorWidget.border": border,
        "editorSuggestWidget.background": card,
        "editorSuggestWidget.border": border,
        "editorSuggestWidget.selectedBackground": muted,
        "editorSuggestWidget.highlightForeground": fg,
        "editorHoverWidget.background": card,
        "editorHoverWidget.border": border,
        "editorStickyScroll.background": code,
        "editorStickyScrollHover.background": muted,
        "peekView.border": accent,
        "peekViewEditor.background": code,
        "peekViewEditor.matchHighlightBackground": "#ffd33d33",
        "peekViewResult.background": card,
        "peekViewResult.selectionBackground": muted,
        "peekViewResult.matchHighlightBackground": "#ffd33d33",
        "peekViewTitle.background": card,
        "diffEditor.insertedTextBackground": added + "1a",
        "diffEditor.removedTextBackground": deleted + "1a",
        "minimap.background": code,
        "scrollbar.shadow": "#00000000",
        "scrollbarSlider.background": tint("14"),
        "scrollbarSlider.hoverBackground": tint("1f"),
        "scrollbarSlider.activeBackground": tint("29"),

        "panel.background": background,
        "panel.border": border,
        "panelTitle.activeBorder": fg,
        "panelTitle.activeForeground": fg,
        "panelTitle.inactiveForeground": ring,
        "panelInput.border": border,
        "terminal.background": terminal,
        "terminal.foreground": terminal_fg,
        "terminalCursor.foreground": fg,
        "terminal.selectionBackground": selection,
        "terminal.tab.activeBorder": fg,

        "button.background": primary,
        "button.foreground": on_primary,
        "button.hoverBackground": primary + "e6",
        "button.secondaryBackground": muted,
        "button.secondaryForeground": fg,
        "button.secondaryHoverBackground": accent,
        "button.border": "#00000000",
        "checkbox.background": muted,
        "checkbox.border": border,
        "dropdown.background": card,
        "dropdown.listBackground": card,
        "dropdown.border": border,
        "dropdown.foreground": fg,
        "input.background": tint("0d"),
        "input.border": border,
        "input.foreground": fg,
        "input.placeholderForeground": ring,
        "inputOption.activeBackground": accent,
        "inputOption.activeBorder": "#00000000",
        "inputValidation.errorBorder": red,
        "list.activeSelectionBackground": raised,
        "list.activeSelectionForeground": fg,
        "list.inactiveSelectionBackground": raised,
        "list.inactiveSelectionForeground": fg,
        "list.hoverBackground": tint("0d"),
        "list.hoverForeground": fg,
        "list.focusBackground": raised,
        "list.focusOutline": ring,
        "list.inactiveFocusBackground": raised,
        "list.highlightForeground": fg,
        "tree.indentGuidesStroke": muted,
        "quickInput.background": card,
        "quickInput.foreground": fg,
        "quickInputList.focusBackground": muted,
        "pickerGroup.border": border,
        "pickerGroup.foreground": fg,
        "menu.background": card,
        "menu.foreground": fg,
        "menu.selectionBackground": muted,
        "menu.selectionForeground": fg,
        "menu.border": border,
        "menu.separatorBackground": border,
        "notifications.background": card,
        "notifications.foreground": fg,
        "notifications.border": border,
        "notificationCenterHeader.background": card,
        "notificationCenterHeader.foreground": muted_fg,
        "notificationsErrorIcon.foreground": red,
        "notificationsWarningIcon.foreground": attention,
        "notificationsInfoIcon.foreground": constant,
        "progressBar.background": primary,
        "settings.headerForeground": fg,
        "settings.modifiedItemIndicator": constant,
        "welcomePage.tileBackground": card,
        "debugToolBar.background": card,

        "gitDecoration.addedResourceForeground": added,
        "gitDecoration.untrackedResourceForeground": added,
        "gitDecoration.modifiedResourceForeground": constant,
        "gitDecoration.deletedResourceForeground": deleted,
        "gitDecoration.conflictingResourceForeground": attention,
        "gitDecoration.ignoredResourceForeground": ring,
        "gitDecoration.submoduleResourceForeground": ring,
    }
    # Terminal ANSI colors from the snippet theme.
    colors.update(ansi)
    # Brackets share one color at every depth, as in the snippets.
    colors.update({f"editorBracketHighlight.foreground{i}": bracket for i in range(1, 7)})

    # TextMate rules for VS Code's own grammars (used before rust-analyzer starts,
    # and for other languages). The snippet theme's rules come first unchanged.
    extra = [
        ("Symbol operators", [
            "keyword.operator.arithmetic", "keyword.operator.math", "keyword.operator.assignment",
            "keyword.operator.comparison", "keyword.operator.relational", "keyword.operator.logical",
            "keyword.operator.bitwise", "keyword.operator.borrow", "keyword.operator.dereference",
            "keyword.operator.arrow", "keyword.operator.range", "keyword.operator.ternary",
            "keyword.operator.spread", "keyword.operator.rest", "keyword.operator.increment",
            "keyword.operator.decrement", "keyword.operator.sigil",
        ], {"foreground": symbol}),
        ("Delimiting operators", [
            "keyword.operator.namespace", "keyword.operator.access", "keyword.operator.key-value",
            "keyword.operator.type.annotation", "punctuation.separator", "punctuation.terminator",
            "punctuation.accessor",
        ], {"foreground": punct}),
        ("Try operator", ["keyword.operator.question"], {"foreground": keyword}),
        ("Brackets", [
            "punctuation.brackets", "punctuation.section.block", "punctuation.section.braces",
            "punctuation.section.parens", "punctuation.section.brackets", "punctuation.definition.parameters",
            "punctuation.definition.typeparameters", "punctuation.definition.generic",
            "punctuation.definition.block", "meta.brace",
        ], {"foreground": bracket}),
        ("Lifetime quote", ["punctuation.definition.lifetime"], {"foreground": symbol}),
        ("Attributes", ["meta.attribute", "entity.other.attribute-name"], {"foreground": macro}),
        ("Attribute hash", ["punctuation.definition.attribute"], {"foreground": punct}),
        ("Macros", ["entity.name.function.macro", "support.function.macro"], {"foreground": macro}),
        ("Functions", ["entity.name.function.method", "support.function"], {"foreground": function}),
        ("Types", [
            "entity.name.type", "entity.name.type.primitive", "entity.name.type.numeric",
            "entity.name.type.trait", "entity.name.type.struct", "entity.name.type.enum",
            "entity.name.type.union", "entity.name.type.declaration", "entity.name.type.parameter",
            "support.type.primitive", "support.class", "entity.name.class",
        ], {"foreground": typ}),
        ("Constants", ["constant.other.caps", "constant.language", "constant.character"], {"foreground": constant}),
        ("Char literals", ["string.quoted.single.char"], {"foreground": constant}),
        ("Escapes", ["constant.character.escape"], {"foreground": constant}),
        ("Numbers", ["constant.numeric"], {"foreground": number}),
        ("Parameters", ["variable.parameter", "variable.parameter.function"], {"foreground": parameter}),
        ("Locals", ["variable.other", "variable.other.readwrite", "variable.other.property", "variable.other.member"], {"foreground": variable}),
        ("self", ["variable.language", "variable.language.self"], {"foreground": self_}),
        ("mut", ["storage.modifier.mut"], {"foreground": red}),
        ("Namespaces", ["entity.name.namespace", "entity.name.module", "entity.name.scope-resolution"], {"foreground": namespace}),
        ("Doc comments", ["comment.line.documentation", "comment.block.documentation"], {"foreground": comment}),
    ]
    token_colors = list(src["tokenColors"]) + [
        {"name": name, "scope": scope, "settings": settings} for name, scope, settings in extra
    ]

    s = lambda c, **kw: dict(foreground=c, **kw)
    semantic = {
        # Standard LSP types.
        "namespace": s(namespace),
        "type": s(typ), "class": s(typ), "struct": s(typ), "enum": s(typ), "interface": s(typ),
        "typeParameter": s(typ), "enumMember": s(typ),
        "parameter": s(parameter),
        "variable": s(variable),
        "property": s(variable),
        "function": s(function), "method": s(function),
        "macro": s(macro), "decorator": s(macro),
        "keyword": s(keyword), "modifier": s(keyword),
        "comment": s(comment),
        "string": s(string),
        "number": s(number),
        "regexp": s(regexp),
        "operator": s(symbol),
        "event": s(variable),

        # rust-analyzer types.
        "angle": s(bracket), "brace": s(bracket), "bracket": s(bracket), "parenthesis": s(bracket),
        "arithmetic": s(symbol), "bitwise": s(symbol), "comparison": s(symbol), "logical": s(symbol),
        "attribute": s(macro), "builtinAttribute": s(macro), "deriveHelper": s(macro),
        "toolModule": s(macro), "procMacro": s(macro),
        "attributeBracket": s(punct),
        "derive": s(typ),
        "boolean": s(constant),
        "builtinType": s(typ), "typeAlias": s(typ), "union": s(typ), "selfTypeKeyword": s(typ),
        "character": s(constant),
        "escapeSequence": s(constant),
        "invalidEscapeSequence": s(invalid, underline=True),
        "formatSpecifier": s(string),
        "const": s(constant), "static": s(constant), "constParameter": s(constant),
        "colon": s(punct), "comma": s(punct), "dot": s(punct), "semicolon": s(punct),
        "punctuation": s(punct),
        "macroBang": s(macro),
        "label": s(typ),
        "lifetime": s(typ),
        "selfKeyword": s(self_),
        "unresolvedReference": {"underline": False},

        # Modifiers, one entry each so every kind can be tuned on its own.
        "keyword.controlFlow": s(keyword),
        "keyword.async": s(keyword),
        "keyword.unsafe": s(keyword),
        "operator.controlFlow": s(keyword),   # ?
        "operator.unsafe": s(symbol),         # deref of a raw pointer
        "namespace.crateRoot": s(namespace),
        "namespace.library": s(namespace),
        "function.declaration": s(function), "method.declaration": s(function),
        "function.library": s(function), "method.library": s(function),
        "function.defaultLibrary": s(function), "method.defaultLibrary": s(function),
        "function.unsafe": s(function), "method.unsafe": s(function),
        "function.async": s(function), "method.async": s(function),
        "method.trait": s(function), "method.consuming": s(function),
        "method.reference": s(function), "method.mutable": s(function),
        "macro.library": s(macro), "macro.defaultLibrary": s(macro),
        "struct.declaration": s(typ), "enum.declaration": s(typ), "interface.declaration": s(typ),
        "struct.library": s(typ), "enum.library": s(typ), "interface.library": s(typ),
        "struct.defaultLibrary": s(typ), "enum.defaultLibrary": s(typ), "interface.defaultLibrary": s(typ),
        "typeParameter.declaration": s(typ),
        "enumMember.defaultLibrary": s(typ),
        "variable.declaration": s(variable),
        "variable.mutable": s(variable),
        "variable.reference": s(variable),
        "variable.consuming": s(variable),
        "variable.callable": s(variable),
        "variable.constant": s(constant),
        "variable.static": s(constant),
        "variable.unsafe": s(variable),
        "parameter.declaration": s(parameter),
        "parameter.mutable": s(parameter),
        "parameter.reference": s(parameter),
        "parameter.consuming": s(parameter),
        "parameter.callable": s(parameter),
        "property.declaration": s(variable),
        "property.trait": s(variable),
        "property.unsafe": s(variable),
        "selfKeyword.mutable": s(self_),
        "selfKeyword.reference": s(self_),
        "selfKeyword.consuming": s(self_),
        "static.mutable": s(constant),
        "*.mutable": {"underline": False},
        "*.deprecated": {"strikethrough": True},
        "comment.documentation": s(comment),
        "*.intraDocLink": s(constant, underline=True),
    }

    theme = {
        "$schema": "vscode://schemas/color-theme",
        "name": f"icedcn {mode}",
        "type": mode,
        "semanticHighlighting": True,
        "colors": colors,
        "semanticTokenColors": semantic,
        "tokenColors": token_colors,
    }
    json.dump(theme, open(out, "w"), indent=2)
    open(out, "a").write("\n")
    print(mode + ":", len(colors), "colors,", len(semantic), "semantic,", len(token_colors), "textmate rules")


for mode in sys.argv[1:] or MODES:
    build(mode, os.path.join(here, "themes", f"icedcn-{mode}-color-theme.json"))
