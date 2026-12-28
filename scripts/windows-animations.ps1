param([ValidateSet('show', 'on', 'off')][string]$State = 'show')
$ErrorActionPreference = 'Stop'
Add-Type -Namespace Ci -Name User32 -MemberDefinition @'
[DllImport("user32.dll", SetLastError = true, EntryPoint = "SystemParametersInfoW")]
public static extern bool Read(uint action, uint param, out int value, uint winIni);
[DllImport("user32.dll", SetLastError = true, EntryPoint = "SystemParametersInfoW")]
public static extern bool Write(uint action, uint param, IntPtr value, uint winIni);
'@
function Read-Animations {
    $value = 0
    if (-not [Ci.User32]::Read(0x1042, 0, [ref]$value, 0)) { throw 'SPI_GETCLIENTAREAANIMATION failed' }
    $value -ne 0
}
if ($State -ne 'show') {
    $wanted = $State -eq 'on'
    if (-not [Ci.User32]::Write(0x1043, 0, [IntPtr][int]$wanted, 2)) { throw 'SPI_SETCLIENTAREAANIMATION failed' }
    if ((Read-Animations) -ne $wanted) { throw "client area animations did not turn $State" }
}
"client area animations (SPI_GETCLIENTAREAANIMATION): $(Read-Animations)"
