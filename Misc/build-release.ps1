# Copyright (c) 2027 Symfona contributors
# Modified: builds and names Symfona releases
# Builds the signed arm64 APK and the update.json that go on a GitHub release.
# Needs the signing key next to this repository, in ..\keys. The key must never be committed: every update must carry it.
# NotesFile holds what changed, as plain "- " lines: the app shows it to users exactly as written when it offers the update.
param([Parameter(Mandatory = $true)][string]$NotesFile)
$ErrorActionPreference = 'Stop'
$notes = ([IO.File]::ReadAllText((Resolve-Path $NotesFile)) -replace "`r`n", "`n").Trim()
if (-not $notes) { throw "Release notes are empty: $NotesFile" }
$repo = Split-Path $PSScriptRoot -Parent
$root = Split-Path $repo -Parent
$keyStore = Join-Path $root 'keys\musicbay-release.jks'
$password = Join-Path $root 'keys\musicbay-release.pass'
if (-not (Test-Path $keyStore)) { throw "Signing key not found: $keyStore" }

# through the environment: the signing tool cannot take a password file whose path has spaces
$env:MUSICBAY_KEY_PASS = [IO.File]::ReadAllText($password)
$env:DOTNET_ROOT = "$env:LOCALAPPDATA\Microsoft\dotnet"
$env:PATH = "$env:DOTNET_ROOT;$env:PATH"
$project = Join-Path $repo 'Seeker\Seeker.csproj'
$arguments = @(
    $project, '-c', 'Release', '-f', 'net10.0-android36.0',
    '-p:AndroidPackageFormat=apk', '-p:MusicBayAbis=android-arm64', '-p:UseRustClient=true',
    '-p:AndroidKeyStore=true', "-p:AndroidSigningKeyStore=$keyStore", '-p:AndroidSigningKeyAlias=musicbay',
    '-p:AndroidSigningKeyPass=env:MUSICBAY_KEY_PASS', '-p:AndroidSigningStorePass=env:MUSICBAY_KEY_PASS',
    "-p:AndroidSdkDirectory=$env:LOCALAPPDATA\Android\Sdk",
    '-nologo', '-v:q', '-clp:ErrorsOnly'
)
& (Join-Path $repo 'rust\build-android.ps1')
# always from clean: an incremental build can produce an APK that crashes at launch
dotnet build @arguments -t:Clean
if ($LASTEXITCODE -ne 0) { throw 'Clean failed' }
dotnet build @arguments -t:SignAndroidPackage
if ($LASTEXITCODE -ne 0) { throw 'Build failed' }

$version = ([xml](Get-Content (Join-Path $repo 'Seeker\Properties\AndroidManifest.xml'))).manifest.versionName
New-Item -ItemType Directory -Force (Join-Path $root 'release') | Out-Null
$output = Join-Path $root "release\Symfona-$version.apk"
Copy-Item (Join-Path $repo 'Seeker\bin\Release\net10.0-android36.0\app.symfona-Signed.apk') $output -Force
$update = Join-Path $root 'release\update.json'
$json = @{ version = "v$version"; notes = $notes; apk = "https://github.com/1AbidD/Symfona/releases/download/v$version/Symfona-$version.apk" } | ConvertTo-Json
[IO.File]::WriteAllText($update, $json, (New-Object Text.UTF8Encoding($false)))
Write-Output "Built $output"
Write-Output "Built $update"
Write-Output "Publish it: open https://github.com/1AbidD/Symfona/releases/new, use the tag v$version, and attach both files and LICENSE"
