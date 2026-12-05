param(
    [Parameter(Mandatory = $true)][string]$Exe,
    [string]$Sandbox = "",
    [int]$StartupTimeoutSec = 15,
    # Optional file for the driven process's stderr (runtime diagnostics such as "[ui] ..." lines).
    [string]$StderrLog = ""
)
# Drives a natively built ui{} window from outside the process (real Win32 widgets, no headless model).
# Flow: type a path into the EDIT -> click the buttons -> read the LISTBOX -> assert on files on disk.
# The target exe must be built from tests/probe_realwin.aine (rule IMG_ -> p_, journal written to cwd).
# Exit code: 0 = all expectations met, 1 = an expectation failed, 2 = the window never showed up.
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
Add-Type @"
using System;
using System.Text;
using System.Collections.Generic;
using System.Runtime.InteropServices;
public static class Drive {
    public delegate bool EnumProc(IntPtr h, IntPtr l);
    [DllImport("user32.dll")] public static extern bool EnumWindows(EnumProc cb, IntPtr l);
    [DllImport("user32.dll")] public static extern bool EnumChildWindows(IntPtr p, EnumProc cb, IntPtr l);
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
    [DllImport("user32.dll", CharSet = CharSet.Unicode, ExactSpelling = true)] public static extern int GetClassNameW(IntPtr h, StringBuilder s, int n);
    [DllImport("user32.dll", CharSet = CharSet.Unicode, ExactSpelling = true)] public static extern int GetWindowTextW(IntPtr h, StringBuilder s, int n);
    [DllImport("user32.dll", CharSet = CharSet.Unicode, ExactSpelling = true)] public static extern IntPtr SendMessageTimeoutW(IntPtr h, uint m, IntPtr w, IntPtr l, uint flags, uint timeout, out IntPtr res);
    [DllImport("user32.dll", EntryPoint = "SendMessageTimeoutW", CharSet = CharSet.Unicode, ExactSpelling = true)] public static extern IntPtr SendMessageTimeoutStrW(IntPtr h, uint m, IntPtr w, string l, uint flags, uint timeout, out IntPtr res);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);

    static string Cls(IntPtr h) { StringBuilder sb = new StringBuilder(256); GetClassNameW(h, sb, 256); return sb.ToString(); }
    static string Txt(IntPtr h) { StringBuilder sb = new StringBuilder(1024); GetWindowTextW(h, sb, 1024); return sb.ToString(); }

    public static IntPtr FindMain(uint pid, string cls) {
        IntPtr found = IntPtr.Zero;
        EnumWindows(delegate(IntPtr h, IntPtr l) {
            uint p; GetWindowThreadProcessId(h, out p);
            if (p == pid && IsWindowVisible(h) && Cls(h) == cls) { found = h; return false; }
            return true;
        }, IntPtr.Zero);
        return found;
    }
    // "hwnd|class|text" per child, in enumeration order.
    public static List<string> Children(IntPtr parent) {
        List<string> o = new List<string>();
        EnumChildWindows(parent, delegate(IntPtr h, IntPtr l) {
            o.Add(h.ToInt64() + "|" + Cls(h) + "|" + Txt(h));
            return true;
        }, IntPtr.Zero);
        return o;
    }
    // SMTO_ABORTIFHUNG with a timeout, so a deadlocked target cannot hang the driver.
    public static long Send(IntPtr h, uint msg, long w, long l) {
        IntPtr res;
        IntPtr r = SendMessageTimeoutW(h, msg, new IntPtr(w), new IntPtr(l), 2, 8000, out res);
        if (r == IntPtr.Zero) return -999999;
        return res.ToInt64();
    }
    public static string ListText(IntPtr h, int idx) {
        IntPtr buf = Marshal.AllocHGlobal(8192);
        try {
            Send(h, 0x0189, idx, buf.ToInt64());  // LB_GETTEXT (marshaled across processes by the system)
            return Marshal.PtrToStringUni(buf);
        } finally { Marshal.FreeHGlobal(buf); }
    }
    public static string[] ListAll(IntPtr h) {
        long n = Send(h, 0x018B, 0, 0);            // LB_GETCOUNT
        List<string> o = new List<string>();
        for (int i = 0; i < n; i++) o.Add(ListText(h, i));
        return o.ToArray();
    }
    // Cross-process SetWindowText only rewrites the kernel-side cached caption: the control itself
    // never sees the text (WM_GETTEXT inside the owner process still returns ""). WM_SETTEXT is
    // marshaled by the system and reaches the control's own window procedure.
    public static void SetText(IntPtr h, string s) {
        IntPtr res;
        SendMessageTimeoutStrW(h, 0x000C, IntPtr.Zero, s, 2, 8000, out res);  // WM_SETTEXT
    }
    // Reads the control's real text (WM_GETTEXT), not the cached caption.
    public static string Text(IntPtr h) {
        IntPtr buf = Marshal.AllocHGlobal(8192);
        try {
            Send(h, 0x000D, 4096, buf.ToInt64());
            return Marshal.PtrToStringUni(buf);
        } finally { Marshal.FreeHGlobal(buf); }
    }
    public static void Fore(IntPtr h) { SetForegroundWindow(h); }
}
"@

$BM_CLICK = 0x00F5
$fail = 0
$completed = $false
function Check([bool]$cond, [string]$what) {
    if ($cond) { "  ok   " + $what } else { "  FAIL " + $what; $script:fail += 1 }
}
function ShowList([IntPtr]$list, [string]$stage) {
    # Logging only; the rows are left in $script:lastList (a function must not mix both streams).
    $script:lastList = @([Drive]::ListAll($list))
    "listbox@" + $stage + " (" + $script:lastList.Count + " rows)"
    foreach ($ln in $script:lastList) { "    | " + $ln }
}
function Click([IntPtr]$main, [IntPtr]$btn, [string]$what) {
    [Drive]::Fore($main)
    Start-Sleep -Milliseconds 200
    [void][Drive]::Send($btn, $BM_CLICK, 0, 0)
    Start-Sleep -Milliseconds 700
    "clicked " + $what
}

# Button captions are matched by code point so this script file stays pure ASCII.
$capLoad  = [string]([char]0x52A0) + [string]([char]0x8F7D)
$capApply = [string]([char]0x5E94) + [string]([char]0x7528)
$capUndo  = [string]([char]0x64A4) + [string]([char]0x9500)

if ($Sandbox -eq "") { $Sandbox = Join-Path ([System.IO.Path]::GetTempPath()) ("hyacine_realwin_" + (Get-Date -Format "yyyyMMdd_HHmmss")) }
$cwd = Join-Path $Sandbox "cwd"
$photos = Join-Path $Sandbox "photos"
foreach ($d in @($cwd, $photos)) { [void](New-Item -ItemType Directory -Force -Path $d) }
foreach ($f in @("IMG_1.jpg", "IMG_2.jpg", "keep.txt")) { Set-Content -Path (Join-Path $photos $f) -Value "x" -NoNewline }
"sandbox=" + $Sandbox

if ($StderrLog -eq "") {
    $p = Start-Process -FilePath $Exe -WorkingDirectory $cwd -PassThru
} else {
    $p = Start-Process -FilePath $Exe -WorkingDirectory $cwd -PassThru -RedirectStandardError $StderrLog
}
try {
    $main = [IntPtr]::Zero
    $deadline = (Get-Date).AddSeconds($StartupTimeoutSec)
    while ($main -eq [IntPtr]::Zero -and (Get-Date) -lt $deadline) {
        Start-Sleep -Milliseconds 250
        if ($p.HasExited) { break }
        $main = [Drive]::FindMain([uint32]$p.Id, "aine_window")
    }
    if ($main -eq [IntPtr]::Zero) {
        "no visible aine_window (exited=" + $p.HasExited + ")"
        exit 2
    }
    $kids = [Drive]::Children($main)
    "children (" + $kids.Count + ")"
    $kids | ForEach-Object { "  " + $_ }

    $edit = [IntPtr]::Zero; $list = [IntPtr]::Zero
    $bLoad = [IntPtr]::Zero; $bApply = [IntPtr]::Zero; $bUndo = [IntPtr]::Zero
    foreach ($k in $kids) {
        $parts = $k.Split('|')
        $h = [IntPtr][int64]$parts[0]
        if ($parts[1] -eq "Edit" -and $edit -eq [IntPtr]::Zero) { $edit = $h }
        if ($parts[1] -eq "ListBox" -and $list -eq [IntPtr]::Zero) { $list = $h }
        if ($parts[1] -eq "Button") {
            if ($parts[2] -eq $capLoad) { $bLoad = $h }
            if ($parts[2] -eq $capApply) { $bApply = $h }
            if ($parts[2] -eq $capUndo) { $bUndo = $h }
        }
    }
    "edit=" + $edit + " list=" + $list + " load=" + $bLoad + " apply=" + $bApply + " undo=" + $bUndo
    Check ($edit -ne [IntPtr]::Zero -and $list -ne [IntPtr]::Zero -and $bLoad -ne [IntPtr]::Zero -and $bApply -ne [IntPtr]::Zero -and $bUndo -ne [IntPtr]::Zero) "controls found (EDIT, LISTBOX, 3 BUTTONs)"

    # 1) type the path into the real EDIT control
    [Drive]::SetText($edit, $photos)
    Start-Sleep -Milliseconds 300
    Check ([Drive]::Text($edit) -eq $photos) "EDIT holds the typed path"

    # 2) load
    Click $main $bLoad "load"
    ShowList $list "after-load"
    $afterLoad = $script:lastList
    Check ($afterLoad.Count -eq 4) "listbox has 4 rows after load (summary + 3 files)"
    Check ([bool]($afterLoad | Where-Object { $_ -match "IMG_1\.jpg" })) "a row mentions IMG_1.jpg"

    # 3) apply
    Click $main $bApply "apply"
    ShowList $list "after-apply"
    $afterApply = $script:lastList
    Check (Test-Path (Join-Path $photos "p_1.jpg")) "p_1.jpg exists after apply"
    Check (Test-Path (Join-Path $photos "p_2.jpg")) "p_2.jpg exists after apply"
    Check (-not (Test-Path (Join-Path $photos "IMG_1.jpg"))) "IMG_1.jpg is gone after apply"
    Check (Test-Path (Join-Path $photos "keep.txt")) "keep.txt untouched"
    Check ($afterApply.Count -eq 5) "listbox has 5 rows after apply (4 + result line)"
    $journal = @(Get-ChildItem -Path $cwd -Filter "j_realwin_*.jsonl" -File)
    Check ($journal.Count -ge 1) "journal written to cwd"

    # 4) undo
    Click $main $bUndo "undo"
    ShowList $list "after-undo"
    $afterUndo = $script:lastList
    Check (Test-Path (Join-Path $photos "IMG_1.jpg")) "IMG_1.jpg restored after undo"
    Check (Test-Path (Join-Path $photos "IMG_2.jpg")) "IMG_2.jpg restored after undo"
    Check (-not (Test-Path (Join-Path $photos "p_1.jpg"))) "p_1.jpg is gone after undo"
    Check (-not (Test-Path (Join-Path $photos "p_2.jpg"))) "p_2.jpg is gone after undo"
    Check ($afterUndo.Count -eq 5) "listbox has 5 rows after undo"

    "final photos dir: " + ((Get-ChildItem -Path $photos -Name) -join ", ")
    $script:completed = $true
} catch {
    # An exception must never be able to look like a pass.
    "EXCEPTION " + $_.Exception.Message
    $script:fail += 1
} finally {
    if (-not $p.HasExited) { $p.Kill() }
}
if (-not $completed) { "ABORTED before the last check"; $fail += 1 }
if ($fail -eq 0) { "REALWIN PASS" } else { "REALWIN FAIL (" + $fail + " failed checks)" }
exit ([int]($fail -gt 0))
