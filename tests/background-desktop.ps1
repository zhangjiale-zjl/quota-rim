param([Parameter(Mandatory)][string]$Executable)

# Based on Gitroom's isolated desktop launcher. Only the test host runs there.
$ErrorActionPreference = 'Stop'
Add-Type -TypeDefinition @'
using System;
using System.ComponentModel;
using System.Runtime.InteropServices;
using System.Text;
using Microsoft.Win32.SafeHandles;

public static class QuotaRimDesktop {
    const uint CreateWindow = 0x0002;
    const uint MaximumAllowed = 0x02000000;
    const uint UseStandardHandles = 0x00000100;
    const uint CreateNoWindow = 0x08000000;
    const uint DuplicateSameAccess = 0x00000002;
    const uint HostTimeoutMs = 135000;
    const uint WaitTimeout = 258;
    const uint TimedOut = 124;
    const int StandardInput = -10;
    const int StandardOutput = -11;
    const int StandardError = -12;

    sealed class DesktopHandle : SafeHandleZeroOrMinusOneIsInvalid {
        public DesktopHandle() : base(true) {}
        protected override bool ReleaseHandle() { return CloseDesktop(handle); }
    }

    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
    struct StartupInfo {
        public int size;
        public string reserved, desktop, title;
        public uint x, y, width, height, columns, rows, fill, flags;
        public ushort show, reservedSize;
        public IntPtr reservedData, input, output, error;
    }

    [StructLayout(LayoutKind.Sequential)]
    struct ProcessInfo {
        public IntPtr process, thread;
        public uint processId, threadId;
    }

    [DllImport("user32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    static extern DesktopHandle CreateDesktop(string name, IntPtr device, IntPtr mode,
        uint flags, uint access, IntPtr security);
    [DllImport("user32.dll")] static extern bool CloseDesktop(IntPtr desktop);
    [DllImport("kernel32.dll", SetLastError = true)]
    static extern bool TerminateProcess(SafeFileHandle process, uint code);
    [DllImport("kernel32.dll")] static extern IntPtr GetCurrentProcess();
    [DllImport("kernel32.dll")] static extern IntPtr GetStdHandle(int number);
    [DllImport("kernel32.dll", SetLastError = true)]
    static extern bool DuplicateHandle(IntPtr source, IntPtr handle, IntPtr target,
        out SafeFileHandle duplicate, uint access, bool inherit, uint options);
    [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    static extern bool CreateProcess(string image, StringBuilder command, IntPtr processSecurity,
        IntPtr threadSecurity, bool inherit, uint flags, IntPtr environment, string directory,
        ref StartupInfo startup, out ProcessInfo result);
    [DllImport("kernel32.dll", SetLastError = true)]
    static extern uint WaitForSingleObject(SafeFileHandle handle, uint milliseconds);
    [DllImport("kernel32.dll", SetLastError = true)]
    static extern bool GetExitCodeProcess(SafeFileHandle handle, out uint code);

    static SafeFileHandle InheritStandardHandle(int number) {
        var process = GetCurrentProcess();
        SafeFileHandle duplicate;
        if (!DuplicateHandle(process, GetStdHandle(number), process, out duplicate,
            0, true, DuplicateSameAccess))
            throw new Win32Exception();
        return duplicate;
    }

    public static int Run(string desktopName, string image, string command) {
        using (var desktop = CreateDesktop(desktopName, IntPtr.Zero, IntPtr.Zero, 0,
            MaximumAllowed | CreateWindow, IntPtr.Zero))
        using (var input = InheritStandardHandle(StandardInput))
        using (var output = InheritStandardHandle(StandardOutput))
        using (var error = InheritStandardHandle(StandardError)) {
            if (desktop.IsInvalid) throw new InvalidOperationException("Could not create the test desktop.");
            var startup = new StartupInfo {
                size = Marshal.SizeOf(typeof(StartupInfo)), desktop = desktopName,
                flags = UseStandardHandles, input = input.DangerousGetHandle(),
                output = output.DangerousGetHandle(), error = error.DangerousGetHandle()
            };
            ProcessInfo child;
            if (!CreateProcess(image, new StringBuilder(command), IntPtr.Zero, IntPtr.Zero, true,
                CreateNoWindow, IntPtr.Zero, null, ref startup, out child))
                throw new Win32Exception();
            using (var process = new SafeFileHandle(child.process, true))
            using (var thread = new SafeFileHandle(child.thread, true)) {
                uint code;
                uint result = WaitForSingleObject(process, HostTimeoutMs);
                if (result == WaitTimeout) {
                    if (!TerminateProcess(process, TimedOut)) throw new Win32Exception();
                    return (int)TimedOut;
                }
                if (result != 0 || !GetExitCodeProcess(process, out code))
                    throw new Win32Exception();
                return unchecked((int)code);
            }
        }
    }
}
'@


$image = (Get-Item -LiteralPath $Executable -ErrorAction Stop).FullName
if ([IO.Path]::GetFileName($image) -notmatch '^quota_rim-[0-9a-f]+\.exe$') {
    throw 'Expected the QuotaRim Rust test harness.'
}
$env:QUOTARIM_TEST_DESKTOP = 'QuotaRimTest-' + [Guid]::NewGuid().ToString('N')
$command = '"{0}" --exact desktop_e2e::run_isolated --ignored --nocapture' -f $image
exit [QuotaRimDesktop]::Run($env:QUOTARIM_TEST_DESKTOP, $image, $command)
