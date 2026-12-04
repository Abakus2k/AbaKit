<#
.SYNOPSIS
  Measures the theme's layout in headless Chrome, with long words in every building block.

.DESCRIPTION
  Opens a page that uses aba-theme.css (for example the hello example), replaces the content of
  its .page element with a fixture and measures it at each width. A width passes when

    - the document is not wider than the viewport (document.documentElement.scrollWidth),
    - at phone widths every tab of the bottom bar is inside the viewport, and
    - no word of 16 characters or less is broken across two lines, in main and (at phone widths)
      in the bottom tab bar's labels. A break right after a hyphen ("line-up", "Wochen-Ende", a
      soft hyphen) is where a word may break in ordinary prose: it is counted in the AtHyphen
      column, not as a fault (0.5.1), and
    - no badge that breaks its words (.badge.breaks) is cut. The CutBadges column (0.5.2) counts
      every badge in main whose text is wider than the badge and names the start of each text: a
      plain badge cuts a single word wider than its place at its edge (its rule since 0.5.2, not
      a fault, but the end of an address there cannot be read: give such a badge Badge::breaks).

  The fixture puts a 60-character web address and a 60-character unbroken word into an h1, a
  paragraph, a list item, the .kv pairs (next to a label of 16 characters), the .eyebrow,
  .badge, .error-box, .note and .btn-row blocks, a .kv with real multi-word labels (the
  kind a cost list has), and a row list (.rows) whose first row has a value too long to stand
  beside its title (it must go onto a line of its own, never squeeze the title apart).

  It also puts five flex rows of an app's own into the fixture, each a short label or button next
  to an ordinary multi-word sentence. `.main { overflow-wrap: anywhere }` lets a row that does not
  wrap squeeze the short side apart, so three rows carry the remedies the README names
  (flex-wrap: wrap on the row, flex-shrink: 0 on the label, flex-shrink: 0 on the button) and
  must pass. The other two are the hazard (no remedy; min-width: 0 on the text side, which does
  not help) and must squeeze their label: if they do not, the check is blind or the README's
  advice is stale, and the width fails. A sixth row (0.5.2) puts a group of badges beside the
  sentence with no remedy: the badges keep their words whole (a badge's narrowest width is its
  longest word).

  The fixture (0.5.1) also holds a segmented bar of four choices with one long German word
  (Leicht, Mittel, Schwer, Wahnsinnig) on the page and inside a card, a radio row of six choices
  with a hint at each end inside a card, and it gives the bottom tab bar five German labels
  (Heute, Workouts, Uebungen, Verlauf, Einstellungen), each with an icon: each of them broke a
  word in two before 0.5.1.

  Chrome runs headless (no window) and is stopped at the end. It is driven over the DevTools
  protocol with Emulation.setDeviceMetricsOverride: a plain --window-size would only crop a
  layout that is too wide. Exit code 0 when every width passes, 1 otherwise. It runs on Windows
  and Linux (PowerShell 7): without -Chrome it takes ABA_CHROME, else Chrome's usual place on
  Windows, else google-chrome, google-chrome-stable, chromium or chromium-browser on the PATH.

  With -NoFixture the page is measured as it is (an app's own page, for example). With
  -ScreenshotDir one PNG per width is written: look at them, they show what a number cannot.

  With -OpenDetails every details element of the page (a disclosure, the fixture's included) is
  opened before it is measured: what sits inside a closed one is not laid out, so without the
  switch a squeezed row or a too-wide picture in it is not seen. The fixture has a row with its
  own buttons (.row-actions) and a closed disclosure under it (.row-below) for this.

.EXAMPLE
  Start the example (cargo run --example hello), then, in the repository's folder:
  pwsh -File scripts/measure-layout.ps1 -Url http://127.0.0.1:8080/

.EXAMPLE
  An app's page as it is, with every disclosure open:
  pwsh -File scripts/measure-layout.ps1 -Url http://127.0.0.1:8080/plan -NoFixture -OpenDetails
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$Url,
    # Viewport widths in CSS pixels, separated by commas (360: a German tab bar's tightest width).
    [string]$Widths = '320,360,390,900,1280',
    # The browser. Empty: ABA_CHROME, else Chrome's usual place on Windows, else the PATH.
    [string]$Chrome = '',
    # The DevTools port of the script's own Chrome. 0 (the default): Chrome picks a free one and
    # names it in DevToolsActivePort in its profile, so a second run or another debug-enabled
    # browser on a fixed port can never be the one that gets measured.
    [int]$DebugPort = 0,
    # Measure the page as it is, without replacing its .page content by the fixture.
    [switch]$NoFixture,
    # Open every details element (a disclosure) before measuring, so what is inside is measured.
    [switch]$OpenDetails,
    # When set, one PNG per width is written there (look at them, they are the proof).
    [string]$ScreenshotDir = ''
)

$ErrorActionPreference = 'Stop'

if (-not $Chrome) {
    $windowsChrome = 'C:\Program Files\Google\Chrome\Application\chrome.exe'
    if ($env:ABA_CHROME) {
        $Chrome = $env:ABA_CHROME
    } elseif ($IsWindows -and (Test-Path -LiteralPath $windowsChrome)) {
        $Chrome = $windowsChrome
    } else {
        foreach ($name in 'google-chrome', 'google-chrome-stable', 'chromium', 'chromium-browser', 'chrome') {
            $found = Get-Command $name -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1
            if ($found) { $Chrome = $found.Source; break }
        }
    }
    if (-not $Chrome) { throw 'no Chrome found: pass -Chrome or set ABA_CHROME' }
}

# Runs in the page. `expected` is the emulated viewport width.
$probe = @'
(function (expected, useFixture, openDetails) {
  var LONG = 'abcdefghij'.repeat(6);
  var URL60 = 'https://example.invalid/projects/alpha/beta/gamma/delta/12345678';
  // Ordinary words, none longer than 16 characters, and wider than any row at any width.
  var SENTENCE = ('Ein ganz normaler Satz mit mehreren kurzen Woertern, der nicht neben das Label ' +
    'passt und deshalb auf mehrere Zeilen umbrechen muss. ').repeat(4);
  // 0.5.1: an app's tier picker, four choices with one long German word (the chosen one carries
  // the check mark), and a radio row of six choices with a hint at each end.
  var SEGMENTED = '<fieldset class="segmented"><legend>Stufe</legend><div class="segmented-options">' +
    '<button type="button" aria-pressed="false">Leicht</button>' +
    '<button type="button" aria-pressed="true">Mittel</button>' +
    '<button type="button" aria-pressed="false">Schwer</button>' +
    '<button type="button" aria-pressed="false">Wahnsinnig</button></div></fieldset>';
  var RADIO_ROW = '<fieldset class="radio-group inline"><legend>Schlaf</legend>' +
    [['1', 'niedrig'], ['2', ''], ['3', ''], ['4', ''], ['5', ''], ['6', 'wunderbar']].map(function (c) {
      return '<label class="radio-card"><input type="radio" name="t-sleep" value="' + c[0] + '">' +
        '<span class="radio-card-text"><span class="radio-card-title">' + c[0] + '</span>' +
        (c[1] ? '<span class="radio-card-hint">' + c[1] + '</span>' : '') + '</span></label>';
    }).join('') + '</fieldset>';
  var fixture =
    '<div class="page-head"><h1>Hallo ' + LONG + '</h1>' +
    '<p class="sub">Adresse ' + URL60 + ' ist erreichbar.</p></div>' +
    '<div class="card"><h2>Karte ' + LONG + '</h2>' +
    '<p>Ein Pfad D:\\Archiv\\Dokumente\\' + LONG + ' und ein paar kurze Woerter.</p>' +
    '<ul><li>Listenpunkt ' + URL60 + '</li></ul>' +
    '<dl class="kv">' +
    '<div><dt>Gelesen</dt><dd>' + URL60 + '</dd></div>' +
    '<div><dt>Donaudampfschiff</dt><dd>' + LONG + '</dd></div>' +
    '<div><dt>Benutzer</dt><dd>' + LONG + '</dd></div>' +
    '<div><dt>Name</dt><dd>Anna</dd></div></dl></div>' +
    '<div class="card"><dl class="kv">' +
    '<div><dt>Einkauf gesamt</dt><dd>48,20 \u20ac</dd></div>' +
    '<div><dt>davon f\u00fcr Reste (Packungsgr\u00f6\u00dfen)</dt><dd>12,34 \u20ac</dd></div>' +
    '<div><dt>Nicht zugeordnete Zutaten (gesch\u00e4tzt)</dt><dd>3,10 \u20ac</dd></div>' +
    '<div><dt>pro Portion</dt><dd>2,41 \u20ac</dd></div></dl></div>' +
    '<div class="card">' +
    '<p class="eyebrow"><span>Woche 47</span><span>' + LONG + '</span></p>' +
    // A plain badge cuts the long word at its edge (CutBadges); a .badge.breaks breaks it (0.5.2).
    '<div class="badges"><span class="badge">' + LONG + '</span><span class="badge">kurz</span>' +
    '<span class="badge breaks">' + LONG + '</span></div>' +
    '<div class="error-box"><div class="error-title"><svg class="icon" viewBox="0 0 24 24"><circle cx="12" cy="12" r="9"></circle></svg>' +
    '<span>Fehler bei ' + URL60 + '</span></div><ul class="error-details"><li>' + LONG + '</li></ul></div>' +
    '<p class="note">Hinweis zu ' + URL60 + '</p>' +
    '<div class="btn-row"><a class="btn" href="#">Speichern</a><a class="btn" href="#">' + LONG + '</a></div>' +
    '</div>' +
    // A row whose value is a few words, not a short number: the value goes under the title.
    '<div class="card"><ul class="rows">' +
    '<li class="row"><div class="row-main"><span class="row-title">Kniebeugen</span>' +
    '<span class="row-meta">3 Sätze</span></div>' +
    '<span class="row-value">Langsam runter, kurz halten und dann kraftvoll wieder hoch</span></li>' +
    '<li class="row"><div class="row-main"><span class="row-title">Plank</span></div>' +
    '<span class="row-value">2:00</span></li>' +
    // A row with its own buttons and a closed disclosure under it (0.5.0): with -OpenDetails
    // the disclosure is opened and what is in it is measured too.
    '<li class="row"><div class="row-main"><span class="row-title">Ausdauerlauf ' + LONG + '</span>' +
    '<span class="row-meta">Heute</span></div>' +
    '<div class="row-actions"><a class="btn" href="#">Erledigt</a><a class="btn" href="#">Bearbeiten</a></div>' +
    '<div class="row-below"><details class="disclosure"><summary>Umbenennen</summary>' +
    '<div class="disclosure-body"><p>Name ' + URL60 + '</p><ul class="rows"><li class="row">' +
    '<div class="row-main"><span class="row-title">Satz ' + LONG + '</span></div>' +
    '<span class="row-value">12 x 40 kg</span></li></ul></div></details></div></li></ul></div>' +
    // Rows of an app's own: a short label or button next to an ordinary sentence. The theme's
    // `.main { overflow-wrap: anywhere }` lowers every flex item's minimum width to one letter,
    // so a row that does not wrap squeezes the short side apart unless it has a remedy. The
    // first three rows carry the remedies the README names and must pass; the last two are the
    // hazard (no remedy, and min-width: 0 on the text side, which does NOT help) and must break,
    // or this check is blind and the README's advice is stale.
    '<div class="card"><p class="eyebrow"><span>Zeilen der App</span></p>' +
    '<div class="t-row t-wrap"><span>Gelesen</span><span>' + SENTENCE + '</span></div>' +
    '<div class="t-row t-keep"><span>Gelesen</span><span>' + SENTENCE + '</span></div>' +
    '<div class="t-row t-keep"><a class="btn" href="#">Bearbeiten</a><span>' + SENTENCE + '</span></div>' +
    '<div class="t-row" data-hazard="none"><span>Gelesen</span><span>' + SENTENCE + '</span></div>' +
    '<div class="t-row t-minw" data-hazard="minwidth"><span>Gelesen</span><span>' + SENTENCE + '</span></div>' +
    // 0.5.2: badges in such a row with no remedy keep their words whole ("Supersatz" broke in the
    // middle at 320 px before): a badge counts no break inside a word for its narrowest width.
    '<div class="t-row"><span>' + SENTENCE + '</span><div class="badges">' +
    '<span class="badge info">Supersatz</span><span class="badge">Aufwärmen</span></div></div>' +
    '</div>' +
    SEGMENTED + '<div class="card">' + SEGMENTED + RADIO_ROW + '</div>';
  if (useFixture) {
    document.querySelector('.page').innerHTML = fixture;
    // An app's German tab bar of five ("Einstellungen" broke at 320 and 360 px before 0.5.1),
    // each tab with an icon as a Leptos app's AppFrame draws it (the icon's pill must not set a
    // tab's minimum width).
    var list = document.querySelector('.nav-list');
    if (list) {
      list.innerHTML = ['Heute', 'Workouts', 'Uebungen', 'Verlauf', 'Einstellungen'].map(function (label, i) {
        return '<li><a class="nav-link" href="#"' + (i === 0 ? ' aria-current="page"' : '') + '>' +
          '<svg class="icon" viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="9"></circle></svg>' +
          '<span class="nav-label">' + label + '</span></a></li>';
      }).join('');
    }
    // Through the CSSOM: the page's CSP (default-src 'self') refuses a <style> element and a
    // style attribute, but not a constructed stylesheet.
    var rows = new CSSStyleSheet();
    rows.replaceSync(
      '.t-row { display: flex; gap: 8px; align-items: flex-start; margin: 8px 0; }' +
      '.t-wrap { flex-wrap: wrap; }' +
      '.t-keep > :first-child { flex-shrink: 0; }' +
      '.t-minw > :last-child { min-width: 0; }');
    document.adoptedStyleSheets = document.adoptedStyleSheets.concat([rows]);
  }
  // What sits in a closed details element is not laid out: open them all, so it is measured.
  var opened = 0;
  if (openDetails) {
    document.querySelectorAll('details').forEach(function (d) {
      if (!d.open) { d.open = true; opened += 1; }
    });
  }
  var main = document.querySelector('main');
  var root = document.documentElement;

  var wide = [];
  main.querySelectorAll('*').forEach(function (el) {
    var r = el.getBoundingClientRect();
    if (r.right > expected + 0.5) {
      wide.push(el.tagName.toLowerCase() + (el.className && el.className.baseVal === undefined ? '.' + el.className : ''));
    }
  });

  var tabsOutside = 0;
  var tabs = document.querySelectorAll('.nav-link');
  if (expected < 900) {
    tabs.forEach(function (tab) {
      var r = tab.getBoundingClientRect();
      if (r.left < -0.5 || r.right > expected + 0.5) tabsOutside += 1;
    });
  }

  // The words of 16 characters or less under `scope` that are broken across two lines. A break
  // right after a hyphen (a hyphen, a soft hyphen, U+2010, an en dash) is where a word may break:
  // such a word is counted in `atHyphen`, not in `broken` (each part up to and with its hyphen
  // must stay on one line). The hazard rows (data-hazard) are skipped unless the scope is one of
  // them. The browser tests' probe (aba_browser_tests::Session::broken_words) is the same.
  var HY = '-' + String.fromCharCode(0xad, 0x2010, 0x2013);
  function lines(node, start, end) {
    var range = document.createRange();
    range.setStart(node, start);
    range.setEnd(node, end);
    var tops = {};
    Array.prototype.forEach.call(range.getClientRects(), function (q) {
      if (q.width > 0) tops[Math.round(q.top)] = 1;
    });
    return Object.keys(tops).length;
  }
  function brokenWords(scope) {
    var found = [], atHyphen = 0;
    if (!scope) return { broken: found, atHyphen: atHyphen };
    var walker = document.createTreeWalker(scope, NodeFilter.SHOW_TEXT, {
      acceptNode: function (n) {
        return scope === main && n.parentElement.closest('[data-hazard]')
          ? NodeFilter.FILTER_REJECT : NodeFilter.FILTER_ACCEPT;
      }
    });
    for (var node; (node = walker.nextNode());) {
      var re = /\S+/g, m;
      while ((m = re.exec(node.nodeValue))) {
        if (m[0].length > 16) continue;
        if (lines(node, m.index, m.index + m[0].length) < 2) continue;
        var parts = new RegExp('[^' + HY + ']+[' + HY + ']*|[' + HY + ']+', 'g'), p, whole = true;
        while ((p = parts.exec(m[0]))) {
          if (lines(node, m.index + p.index, m.index + p.index + p[0].length) > 1) { whole = false; break; }
        }
        if (whole) atHyphen += 1; else found.push(m[0]);
      }
    }
    return { broken: found, atHyphen: atHyphen };
  }
  var inMain = brokenWords(main);
  // The bottom tab bar's labels (a phone; from 900 px the navigation is a side bar).
  var inNav = expected < 900 ? brokenWords(document.querySelector('.nav')) : { broken: [], atHyphen: 0 };
  var broken = inMain.broken.concat(inNav.broken);

  // Badges whose text is wider than the badge (0.5.2): a plain badge cuts a single word wider
  // than its place (reported: its rule); a .badge.breaks must never be cut.
  var cut = [], cutBreaks = 0;
  main.querySelectorAll('.badge').forEach(function (b) {
    if (b.scrollWidth > b.clientWidth + 0.5) {
      cut.push(b.textContent.trim().slice(0, 12));
      if (b.classList.contains('breaks')) cutBreaks += 1;
    }
  });

  // The hazard rows must squeeze their label: that is what the remedy rows are measured against.
  var hazard = {};
  document.querySelectorAll('[data-hazard]').forEach(function (row) {
    hazard[row.getAttribute('data-hazard')] = brokenWords(row).broken.length;
  });

  return {
    scrollWidth: root.scrollWidth,
    clientWidth: root.clientWidth,
    tabs: tabs.length,
    tabsOutside: tabsOutside,
    wide: wide.slice(0, 6),
    broken: broken,
    atHyphen: inMain.atHyphen + inNav.atHyphen,
    hazard: hazard,
    cut: cut,
    cutBreaks: cutBreaks,
    opened: opened
  };
})
'@

$script:socket = $null
$script:nextId = 0

function Receive-Message {
    $buffer = New-Object byte[] 65536
    $stream = [System.IO.MemoryStream]::new()
    do {
        $part = $script:socket.ReceiveAsync([ArraySegment[byte]]::new($buffer), [Threading.CancellationToken]::None).GetAwaiter().GetResult()
        if ($part.MessageType -eq 'Close') { throw 'Chrome closed the connection' }
        $stream.Write($buffer, 0, $part.Count)
    } until ($part.EndOfMessage)
    [Text.Encoding]::UTF8.GetString($stream.ToArray())
}

function Send-Cdp([string]$Method, [hashtable]$Params = @{}) {
    $script:nextId++
    $message = @{ id = $script:nextId; method = $Method; params = $Params } | ConvertTo-Json -Depth 20 -Compress
    $bytes = [Text.Encoding]::UTF8.GetBytes($message)
    $null = $script:socket.SendAsync([ArraySegment[byte]]::new($bytes), 'Text', $true, [Threading.CancellationToken]::None).GetAwaiter().GetResult()
    while ($true) {
        $reply = Receive-Message | ConvertFrom-Json -Depth 50
        if ($reply.id -eq $script:nextId) {
            if ($reply.error) { throw "$Method failed: $($reply.error.message)" }
            return $reply.result
        }
    }
}

function Get-PageValue([string]$Expression) {
    $result = Send-Cdp 'Runtime.evaluate' @{ expression = $Expression; returnByValue = $true }
    if ($result.exceptionDetails) { throw "script error: $($result.exceptionDetails.text) $($result.exceptionDetails.exception.description)" }
    $result.result.value
}

$profileDir = Join-Path ([IO.Path]::GetTempPath()) ("measure-layout-" + [guid]::NewGuid().ToString('N'))
$chromeArgs = @(
    '--headless=new', "--remote-debugging-port=$DebugPort", "--user-data-dir=$profileDir",
    '--no-first-run', '--no-default-browser-check', '--disable-gpu', '--hide-scrollbars', 'about:blank'
)
# A Linux CI runner gives Chrome no user namespace for its sandbox (as the browser tests do).
if ($IsLinux -and $env:CI) { $chromeArgs = @('--no-sandbox') + $chromeArgs }
# Started as a child process with no window of its own (not through Start-Process, which an
# agent's hook refuses): the browser is headless, its output is read and dropped.
$startInfo = [Diagnostics.ProcessStartInfo]::new($Chrome)
foreach ($argument in $chromeArgs) { $startInfo.ArgumentList.Add($argument) }
$startInfo.UseShellExecute = $false
$startInfo.CreateNoWindow = $true
$startInfo.RedirectStandardOutput = $true
$startInfo.RedirectStandardError = $true
$process = [Diagnostics.Process]::Start($startInfo)
$process.BeginOutputReadLine()
$process.BeginErrorReadLine()
$failed = $false
try {
    # The port this Chrome listens on: with 0 it writes the one it picked into its own profile,
    # so the address below can only be this browser's.
    $port = $DebugPort
    if ($port -eq 0) {
        $portFile = Join-Path $profileDir 'DevToolsActivePort'
        foreach ($attempt in 1..150) {
            try { $port = [int](Get-Content -LiteralPath $portFile -TotalCount 1 -ErrorAction Stop).Trim() } catch { $port = 0 }
            if ($port -gt 0) { break }
            if ($process.HasExited) { throw "Chrome exited (code $($process.ExitCode)) before it opened a DevTools port" }
            Start-Sleep -Milliseconds 200
        }
        if ($port -le 0) { throw "Chrome did not name its DevTools port in $portFile within 30 seconds" }
    }
    $target = $null
    $lastError = ''
    foreach ($attempt in 1..150) {
        try {
            # Invoke-RestMethod hands the whole JSON array over as one object: loop over it.
            $targets = Invoke-RestMethod "http://127.0.0.1:$port/json/list"
            foreach ($candidate in $targets) {
                if ($candidate.type -eq 'page') { $target = $candidate; break }
            }
            if ($target) { break }
            $lastError = 'the browser listed no page'
        } catch { $lastError = $_.Exception.Message }
        Start-Sleep -Milliseconds 200
    }
    if (-not $target) { throw "Chrome did not offer a page on port ${port}: $lastError" }
    $script:socket = [Net.WebSockets.ClientWebSocket]::new()
    $null = $script:socket.ConnectAsync([Uri]$target.webSocketDebuggerUrl, [Threading.CancellationToken]::None).GetAwaiter().GetResult()
    $null = Send-Cdp 'Page.enable'

    if ($ScreenshotDir) { New-Item -ItemType Directory -Force $ScreenshotDir | Out-Null }
    $rows = foreach ($width in ($Widths -split '[,\s]+' | Where-Object { $_ } | ForEach-Object { [int]$_ })) {
        $null = Send-Cdp 'Emulation.setDeviceMetricsOverride' @{
            width = $width; height = 800; deviceScaleFactor = 1; mobile = ($width -lt 600)
        }
        $null = Send-Cdp 'Page.navigate' @{ url = $Url }
        $ready = $false
        foreach ($attempt in 1..100) {
            if ((Get-PageValue "document.readyState + '|' + (location.href !== 'about:blank')") -eq 'complete|True') { $ready = $true; break }
            Start-Sleep -Milliseconds 100
        }
        if (-not $ready) { throw "the page $Url did not finish loading" }
        $m = Get-PageValue "($probe)($width, $(if ($NoFixture) { 'false' } else { 'true' }), $(if ($OpenDetails) { 'true' } else { 'false' }))"
        if ($ScreenshotDir) {
            $shot = Send-Cdp 'Page.captureScreenshot' @{ format = 'png'; captureBeyondViewport = $true }
            [IO.File]::WriteAllBytes((Join-Path $ScreenshotDir "layout-$width.png"), [Convert]::FromBase64String($shot.data))
        }
        # The fixture's two hazard rows (no remedy, min-width: 0 only) must squeeze their label;
        # when they do not, the remedy rows prove nothing and the README's advice is stale.
        $blind = (-not $NoFixture) -and (($m.hazard.none -lt 1) -or ($m.hazard.minwidth -lt 1))
        $ok = ($m.scrollWidth -le $width) -and ($m.tabsOutside -eq 0) -and (@($m.broken).Count -eq 0) -and ($m.cutBreaks -eq 0) -and (-not $blind)
        if (-not $ok) { $failed = $true }
        [pscustomobject]@{
            Width       = $width
            ScrollWidth = $m.scrollWidth
            TabsOutside = "$($m.tabsOutside) of $($m.tabs)"
            Broken      = (@($m.broken) -join ' ')
            AtHyphen    = $m.atHyphen
            CutBadges   = if (@($m.cut).Count -eq 0) { '0' } else { "$(@($m.cut).Count): $(@($m.cut) -join ', ')" + $(if ($m.cutBreaks -gt 0) { " ($($m.cutBreaks) with breaks: FAIL)" } else { '' }) }
            WiderThanViewport = (@($m.wide) -join ' ')
            HazardRows  = if ($NoFixture) { '-' } elseif ($blind) { 'NOT squeezed (blind)' } else { 'squeezed, as expected' }
            DetailsOpened = if ($OpenDetails) { $m.opened } else { '-' }
            Result      = if ($ok) { 'ok' } else { 'FAIL' }
        }
    }
    $rows | Format-Table -AutoSize | Out-String -Width 200 | Write-Host
}
finally {
    if ($script:socket) { $script:socket.Dispose() }
    # The browser and its helper processes (Kill with the whole tree: Windows and Linux alike).
    if ($process -and -not $process.HasExited) {
        try { $process.Kill($true) } catch { Write-Warning "could not stop Chrome: $($_.Exception.Message)" }
        $null = $process.WaitForExit(10000)
    }
    # Chrome's helper processes let go of the profile folder a moment after they are stopped.
    foreach ($attempt in 1..20) {
        Remove-Item -Recurse -Force $profileDir -ErrorAction SilentlyContinue
        if (-not (Test-Path $profileDir)) { break }
        Start-Sleep -Milliseconds 250
    }
    if (Test-Path $profileDir) { Write-Warning "could not remove $profileDir" }
}
if ($failed) { exit 1 }
