# Builds libmusicbay_core.so and libsymfona_ui.so (the themes) for every ABI the app ships (Seeker.csproj RuntimeIdentifiers)
# into rust/target/jniLibs/<abi>/. Then build the app with -p:UseRustCore=true.
if (-not $env:ANDROID_NDK_HOME) {
    $ndk = Get-ChildItem "$env:LOCALAPPDATA\Android\Sdk\ndk" -Directory | Sort-Object Name -Descending | Select-Object -First 1
    if (-not $ndk) { throw 'No Android NDK found. Set ANDROID_NDK_HOME.' }
    $env:ANDROID_NDK_HOME = $ndk.FullName
}
Push-Location $PSScriptRoot
try {
    cargo ndk -t arm64-v8a -t armeabi-v7a -t x86_64 -t x86 -o target/jniLibs build --release -p musicbay-core -p symfona-ui
    if ($LASTEXITCODE -ne 0) { throw "cargo ndk failed ($LASTEXITCODE)" }
} finally {
    Pop-Location
}
