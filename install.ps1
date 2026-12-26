# Installs the latest bloodfetch release for the current user on Windows.
#
# BLOODFETCH_INSTALL_DIR  where to put the binary (default: %LOCALAPPDATA%\Programs\bloodfetch)
# BLOODFETCH_BASE_URL     where to download from (default: the latest GitHub release)

# The block keeps these settings out of the session that runs `irm ... | iex`.
& {
    $ErrorActionPreference = 'Stop'
    $ProgressPreference = 'SilentlyContinue' # The progress bar slows downloads down a lot.

    if ($env:OS -ne 'Windows_NT') {
        throw 'bloodfetch: unsupported system (Windows only; use install.sh on Linux and macOS)'
    }
    # The process variable names the wrong CPU when PowerShell itself runs emulated.
    $cpu = (Get-ItemProperty 'HKLM:\SYSTEM\CurrentControlSet\Control\Session Manager\Environment').PROCESSOR_ARCHITECTURE
    $arch = switch ($cpu) {
        'AMD64' { 'x86_64' }
        'ARM64' { 'arm64' }
        default { throw "bloodfetch: unsupported CPU: $cpu (x86-64 and ARM64 only)" }
    }

    $baseUrl = $env:BLOODFETCH_BASE_URL
    if (-not $baseUrl) { $baseUrl = 'https://github.com/mortezaom/bloodfetch/releases/latest/download' }
    $installDir = $env:BLOODFETCH_INSTALL_DIR
    if (-not $installDir) { $installDir = Join-Path $env:LOCALAPPDATA 'Programs\bloodfetch' }

    $asset = "bloodfetch-windows-$arch.exe"
    $tmp = Join-Path ([IO.Path]::GetTempPath()) ([Guid]::NewGuid())
    New-Item -ItemType Directory $tmp | Out-Null
    try {
        foreach ($name in 'SHA256SUMS.txt', $asset) {
            try {
                Invoke-WebRequest -UseBasicParsing "$baseUrl/$name" -OutFile (Join-Path $tmp $name)
            } catch {
                if ($_.Exception.Response.StatusCode -eq 404) {
                    throw "bloodfetch: $name not found: there is no bloodfetch release for this platform yet"
                }
                throw "bloodfetch: could not download $baseUrl/${name}: $_"
            }
        }

        $expected = Get-Content (Join-Path $tmp 'SHA256SUMS.txt') |
            Where-Object { ($_ -split '\s+')[1] -eq $asset } |
            ForEach-Object { ($_ -split '\s+')[0] }
        if (-not $expected) { throw "bloodfetch: SHA256SUMS.txt has no entry for $asset" }
        if ((Get-FileHash (Join-Path $tmp $asset) -Algorithm SHA256).Hash -ne $expected) {
            throw "bloodfetch: checksum mismatch for $asset, nothing installed"
        }

        $exe = Join-Path $installDir 'bloodfetch.exe'
        New-Item -ItemType Directory -Force $installDir | Out-Null
        Move-Item -Force (Join-Path $tmp $asset) $exe
    } finally {
        Remove-Item -Recurse -Force $tmp
    }
    Write-Output "Installed $(& $exe | Select-Object -First 1) to $exe"

    # Read and write the raw value: [Environment] would replace entries such as %USERPROFILE%\bin
    # with their expanded text.
    $key = Get-Item 'HKCU:\Environment'
    $userPath = $key.GetValue('Path', '', 'DoNotExpandEnvironmentNames')
    if (($userPath -split ';') -notcontains $installDir) {
        $newPath = (@($userPath.TrimEnd(';'), $installDir) | Where-Object { $_ }) -join ';'
        Set-ItemProperty 'HKCU:\Environment' Path $newPath -Type ExpandString
        # Changing any variable this way tells running programs to reload the environment.
        [Environment]::SetEnvironmentVariable('BLOODFETCH_INSTALLER', $null, 'User')
        Write-Output "Added $installDir to your user PATH. Open a new terminal to use bloodfetch elsewhere."
    }
    if (($env:Path -split ';') -notcontains $installDir) { $env:Path += ";$installDir" }
}
