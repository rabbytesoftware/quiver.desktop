function Get-QuiverReleaseUrl {
    [CmdletBinding()]
    param(
        [string] $Repository = 'rabbytesoftware/quiver.desktop',
        [string] $ApiBaseUrl = 'https://api.github.com',
        [string] $Tag = ''
    )

    if ([string]::IsNullOrWhiteSpace($Tag)) {
        return "$ApiBaseUrl/repos/$Repository/releases/latest"
    }
    return "$ApiBaseUrl/repos/$Repository/releases/tags/$Tag"
}

function Get-QuiverArchPattern {
    [CmdletBinding()]
    param([string] $Architecture)

    switch -Regex ($Architecture) {
        '^(AMD64|x64|x86_64)$' { return '(x64|x86_64|amd64)' }
        '^(ARM64|aarch64)$' { return '(arm64|aarch64)' }
        default { return '.' }
    }
}

function Select-QuiverAssetUrl {
    [CmdletBinding()]
    param(
        [Parameter(Mandatory = $true)] $Release,
        [string] $Architecture = 'AMD64'
    )

    $candidates = @($Release.assets | Where-Object { $_.name -match '-setup\.exe$' })
    if ($candidates.Count -eq 0) {
        throw "This release publishes no *-setup.exe asset. Nothing to install."
    }

    $pattern = Get-QuiverArchPattern -Architecture $Architecture
    $narrowed = @($candidates | Where-Object { $_.name -match $pattern })
    if ($narrowed.Count -gt 0) {
        $candidates = $narrowed
    }

    return $candidates[0].browser_download_url
}

function Get-QuiverAssetDigest {
    [CmdletBinding()]
    param(
        [Parameter(Mandatory = $true)] $Release,
        [Parameter(Mandatory = $true)] [string] $AssetUrl
    )

    $asset = @($Release.assets | Where-Object { $_.browser_download_url -eq $AssetUrl })
    if ($asset.Count -eq 0) { return $null }

    $digest = $asset[0].digest
    if ([string]::IsNullOrWhiteSpace($digest)) { return $null }
    if ($digest -notmatch '^sha256:([0-9a-fA-F]{64})$') { return $null }
    return $Matches[1].ToLowerInvariant()
}

function Select-QuiverChecksumsUrl {
    [CmdletBinding()]
    param([Parameter(Mandatory = $true)] $Release)

    $found = @($Release.assets | Where-Object {
            $_.name -match '^(checksums(\.txt)?|SHA256SUMS(\.txt)?)$'
        })
    if ($found.Count -eq 0) {
        return $null
    }
    return $found[0].browser_download_url
}

function Get-QuiverExpectedSum {
    [CmdletBinding()]
    param(
        [Parameter(Mandatory = $true)] [string] $Manifest,
        [Parameter(Mandatory = $true)] [string] $FileName
    )

    foreach ($line in $Manifest -split "\r?\n") {
        $fields = $line.Trim() -split '\s+', 2
        if ($fields.Count -lt 2) { continue }
        $name = $fields[1].Trim().TrimStart('*')
        if ($name -eq $FileName) {
            return $fields[0].Trim()
        }
    }
    return $null
}

function Install-QuiverDesktop {
    [CmdletBinding()]
    param(
        [string] $Tag = '',
        [string] $Repository = 'rabbytesoftware/quiver.desktop',
        [string] $ApiBaseUrl = 'https://api.github.com'
    )

    $ErrorActionPreference = 'Stop'
    $ProgressPreference = 'SilentlyContinue'

    if ($env:OS -ne 'Windows_NT') {
        throw "install.ps1 installs on Windows only. On macOS or Linux use:`n    curl -fsSL https://raw.githubusercontent.com/$Repository/develop/install.sh | bash"
    }

    try {
        $tls12 = [Net.SecurityProtocolType]::Tls12
        [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor $tls12
    }
    catch {
        Write-Verbose "Could not raise the TLS version: $_"
    }

    $architecture = $env:PROCESSOR_ARCHITEW6432
    if ([string]::IsNullOrWhiteSpace($architecture)) {
        $architecture = $env:PROCESSOR_ARCHITECTURE
    }
    Write-Host "Installing Quiver Desktop for windows/$architecture..."

    $releaseUrl = Get-QuiverReleaseUrl -Repository $Repository -ApiBaseUrl $ApiBaseUrl -Tag $Tag
    try {
        $release = Invoke-RestMethod -Uri $releaseUrl -UseBasicParsing -Headers @{
            'Accept'     = 'application/vnd.github+json'
            'User-Agent' = 'quiver-desktop-installer'
        }
    }
    catch {
        throw "Could not read the release list from GitHub ($releaseUrl): $($_.Exception.Message)"
    }

    $assetUrl = Select-QuiverAssetUrl -Release $release -Architecture $architecture
    $fileName = [System.IO.Path]::GetFileName(([System.Uri] $assetUrl).AbsolutePath)

    $workDir = Join-Path ([System.IO.Path]::GetTempPath()) ("quiver-install-" + [System.Guid]::NewGuid().ToString('N'))
    New-Item -ItemType Directory -Path $workDir -Force | Out-Null
    $installer = Join-Path $workDir $fileName

    try {
        Write-Host "Downloading $fileName..."
        try {
            Invoke-WebRequest -Uri $assetUrl -OutFile $installer -UseBasicParsing
        }
        catch {
            throw "Download failed ($assetUrl): $($_.Exception.Message)"
        }

        $expected = Get-QuiverAssetDigest -Release $release -AssetUrl $assetUrl
        if ($null -eq $expected) {
            $checksumsUrl = Select-QuiverChecksumsUrl -Release $release
            if ($null -eq $checksumsUrl) {
                Write-Warning "This release publishes no checksum for $fileName, so the download could not be verified beyond TLS."
            }
            else {
                $manifest = (Invoke-WebRequest -Uri $checksumsUrl -UseBasicParsing).Content
                $expected = Get-QuiverExpectedSum -Manifest $manifest -FileName $fileName
                if ($null -eq $expected) {
                    Write-Warning "The checksum manifest has no entry for $fileName; skipping verification."
                }
            }
        }

        if ($null -ne $expected) {
            $actual = (Get-FileHash -Path $installer -Algorithm SHA256).Hash
            if ($actual -ne $expected.ToUpperInvariant()) {
                throw "Checksum mismatch for ${fileName}: expected $expected, got $actual"
            }
            Write-Host "Checksum verified."
        }

        Write-Host "Running the installer..."
        $process = Start-Process -FilePath $installer -ArgumentList '/S' -Wait -PassThru
        if ($process.ExitCode -ne 0) {
            throw "The installer exited with code $($process.ExitCode)."
        }
    }
    finally {
        Remove-Item -Path $workDir -Recurse -Force -ErrorAction SilentlyContinue
    }

    $installDir = Join-Path $env:LOCALAPPDATA 'Quiver'
    Write-Host "Installed to $installDir"
    Write-Host "Open it with: Start-Process `"$installDir\quiverdesktop.exe`""
    Write-Host "Done."
}

if ($env:QUIVER_INSTALL_SOURCE_ONLY -ne '1') {
    Install-QuiverDesktop -Tag $env:QUIVER_TAG
}
