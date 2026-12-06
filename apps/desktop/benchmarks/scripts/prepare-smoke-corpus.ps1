
param(
  [string]$OutputDirectory = (Join-Path $env:LOCALAPPDATA 'VoiceGecko/model-lab/librispeech-smoke')
)

$ErrorActionPreference = 'Stop'
Get-Command ffmpeg -ErrorAction Stop | Out-Null
New-Item -ItemType Directory -Path $OutputDirectory -Force | Out-Null
$endpoint = 'https://datasets-server.huggingface.co/rows?dataset=hf-internal-testing%2Flibrispeech_asr_dummy&config=clean&split=validation&offset=0&length=73'
$dataset = Invoke-RestMethod $endpoint
$ordinals = @(0, 3, 4, 6, 8, 9, 13, 19, 31, 42, 54, 67)
$clips = foreach ($ordinal in $ordinals) {
  $row = $dataset.rows[$ordinal].row
  if ($row.id -notmatch '^\d+-\d+-\d+$' -or !$row.text -or !$row.audio[0].src) {
    throw "The LibriSpeech API returned an invalid row at index $ordinal"
  }
  $stem = Join-Path $OutputDirectory $row.id
  if (!(Test-Path -LiteralPath "$stem.wav" -PathType Leaf)) {
    curl.exe --silent --show-error --fail --location --retry 2 $row.audio[0].src --output "$stem.flac"
    if ($LASTEXITCODE -ne 0) { throw "Could not download LibriSpeech clip $($row.id)" }
    ffmpeg -loglevel error -nostdin -y -i "$stem.flac" -ac 1 -ar 16000 -c:a pcm_s16le "$stem.partial.wav"
    if ($LASTEXITCODE -ne 0) { throw "Could not decode LibriSpeech clip $($row.id)" }
    Move-Item -LiteralPath "$stem.partial.wav" -Destination "$stem.wav"
  }
  @{ clipId = $row.id; file = "$($row.id).wav"; text = $row.text }
}
$manifest = Join-Path $OutputDirectory 'truth.json'
$json = @{ clips = @($clips) } | ConvertTo-Json -Depth 4
[IO.File]::WriteAllText((Join-Path (Resolve-Path -LiteralPath $OutputDirectory).Path 'truth.json'), $json)
Write-Output "LibriSpeech smoke corpus: $manifest"
