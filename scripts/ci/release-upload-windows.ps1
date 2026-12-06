
param(
  [Parameter(Mandatory = $true)]
  [ValidateSet('-full', '-update')]
  [string]$TagSuffix,
  [Parameter(Mandatory = $true)]
  [string]$ReleaseNameSuffix,
  [Parameter(Mandatory = $true)]
  [string]$ReleaseNotes,
  [Parameter(Mandatory = $true)]
  [string]$BundleDir
)

$ErrorActionPreference = 'Stop'
$repo = 'Lukem121/voicegecko-releases'
$version = (Get-Content 'apps/desktop/package.json' -Raw | ConvertFrom-Json).version
$tag = "app-v$version$TagSuffix"
$title = "App v$version$ReleaseNameSuffix"

$files = @(Get-ChildItem -LiteralPath $BundleDir -Recurse -File | Where-Object {
  $_.Name -like ('*_{0}_x64*' -f $version) -and $_.Extension -in '.msi', '.exe', '.sig'
})
$msi = @($files | Where-Object Extension -eq '.msi')
if ($msi.Count -ne 1) {
  throw "Expected one Windows x64 MSI for version $version, found $($msi.Count)"
}
$installer = $msi[0]
$signaturePath = "$($installer.FullName).sig"
if (-not (Test-Path -LiteralPath $signaturePath -PathType Leaf)) {
  throw "The update signature for $($installer.Name) is missing"
}

# Windows PowerShell converts native stderr into errors even when redirected.
try {
  $ErrorActionPreference = 'Continue'
  $lookup = gh release view $tag --repo $repo 2>&1
  $lookupExit = $LASTEXITCODE
} finally {
  $ErrorActionPreference = 'Stop'
}
if ($lookupExit -ne 0) {
  if (($lookup -join "`n") -notmatch 'release not found') {
    throw "Could not check for existing release $tag"
  }
  gh release create $tag --repo $repo --title $title --notes $ReleaseNotes --latest=false
  if ($LASTEXITCODE -ne 0) { throw "Could not create release $tag" }
}
$assetPaths = @($files.FullName)
gh release upload $tag @assetPaths --repo $repo --clobber
if ($LASTEXITCODE -ne 0) { throw "Could not upload release assets for $tag" }

if ($TagSuffix -eq '-update') {
  # GitHub can normalize the name of an uploaded file (for example, spaces become dots).
  $releaseJson = gh release view $tag --repo $repo --json assets
  if ($LASTEXITCODE -ne 0) { throw "Could not verify the published assets for $tag" }
  $published = @((ConvertFrom-Json -InputObject ($releaseJson -join "`n")).assets | Where-Object {
    $_.name -like ('*_{0}_x64*.msi' -f $version) -and $_.size -eq $installer.Length
  })
  if ($published.Count -ne 1 -or !$published[0].url.StartsWith("https://github.com/$repo/releases/download/$tag/")) {
    throw "Could not identify the published download URL for $($installer.Name)"
  }
  $manifestDir = Join-Path ([IO.Path]::GetTempPath()) ("voicegecko-release-" + [Guid]::NewGuid().ToString('N'))
  New-Item -ItemType Directory -Path $manifestDir | Out-Null
  $manifestPath = Join-Path $manifestDir 'latest.json'
  try {
    $signature = (Get-Content -LiteralPath $signaturePath -Raw).Trim()
    if (!$signature) { throw "The update signature is empty" }
    $manifest = @{
      version = $version
      notes = $ReleaseNotes
      pub_date = [DateTime]::UtcNow.ToString('yyyy-MM-ddTHH:mm:ssZ')
      platforms = @{
        'windows-x86_64' = @{
          signature = $signature
          url = $published[0].url
        }
      }
    } | ConvertTo-Json -Depth 5
    [IO.File]::WriteAllText($manifestPath, $manifest)
    gh release upload $tag $manifestPath --repo $repo --clobber
    if ($LASTEXITCODE -ne 0) { throw "Could not upload updater manifest for $tag" }
    gh release edit $tag --repo $repo --latest
    if ($LASTEXITCODE -ne 0) { throw "Could not mark $tag as the latest release" }
  } finally {
    Remove-Item -LiteralPath $manifestPath -Force -ErrorAction SilentlyContinue
    Remove-Item -LiteralPath $manifestDir -Force -ErrorAction SilentlyContinue
  }
}
