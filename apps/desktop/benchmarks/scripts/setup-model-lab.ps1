
param(
  [ValidateSet('Qwen', 'IQ4_NL', 'NVFP4', 'Streaming')]
  [string[]]$Models = @('Qwen', 'NVFP4'),
  [switch]$WithDraft
)

$ErrorActionPreference = 'Stop'
$root = Join-Path $env:LOCALAPPDATA 'VoiceGecko/model-lab'
$venv = Join-Path $root 'qwen-runtime'
$python = Join-Path $venv 'Scripts/python.exe'
New-Item -ItemType Directory -Path $root -Force | Out-Null

function Invoke-Checked {
  param([string]$Program, [string[]]$Arguments)
  & $Program @Arguments
  if ($LASTEXITCODE -ne 0) { throw "$Program exited with status $LASTEXITCODE" }
}

if (!(Test-Path -LiteralPath $python -PathType Leaf)) {
  Invoke-Checked uv @('venv', '--python', '3.12', $venv)
}

if ($Models -contains 'Qwen') {
  $qwenModel = 'Qwen/Qwen3-ASR-1.7B'
  $qwenRevision = '7278e1e70fe206f11671096ffdd38061171dd6e5'
  Invoke-Checked uv @(
    'tool', 'run', '--from', 'huggingface_hub', 'hf', 'download',
    $qwenModel, '--revision', $qwenRevision, '--local-dir', (Join-Path $root 'qwen')
  )
  Invoke-Checked uv @('pip', 'install', '--python', $python, '--index-url',
    'https://download.pytorch.org/whl/cu128', 'torch==2.9.1+cu128')
  # Install the inference dependencies without the model's demo web applications.
  Invoke-Checked uv @('pip', 'install', '--python', $python, 'transformers==4.57.6',
    'accelerate==1.12.0', 'nagisa==0.2.11', 'librosa', 'soundfile')
  Invoke-Checked uv @('pip', 'install', '--python', $python, '--no-deps', 'qwen-asr==0.0.6')
  Invoke-Checked $python @('-c', 'import torch, qwen_asr; assert torch.cuda.is_available(), "CUDA PyTorch could not see the GPU"')
}

$decoders = @($Models | Where-Object { $_ -in 'IQ4_NL', 'NVFP4' })
if ($decoders.Count -gt 0) {
  $nemoRepo = 'nvidia/NVIDIA-Nemotron-3.5-Transcribe-30B-A4B-GGUF'
  $nemoRevision = 'cbd72f20b96fab06e8106dba70408210fd789794'
  $prefix = 'NVIDIA-Nemotron-3.5-Transcribe-30B-A4B'
  $files = @("$prefix-Encoder-F16.gguf") + @($decoders | ForEach-Object { "$prefix-$_.gguf" })
  if ($WithDraft) {
    $files += "$prefix-DFlash2-BF16.gguf"
  }
  $downloadArgs = @('tool', 'run', '--from', 'huggingface_hub', 'hf', 'download', $nemoRepo)
  $downloadArgs += $files
  $downloadArgs += @('--revision', $nemoRevision, '--local-dir', (Join-Path $root 'nemotron'))
  Invoke-Checked uv $downloadArgs
}

if ($Models -contains 'Streaming') {
  $name = 'nemotron-3.5-asr-streaming-0.6b.q8_0.gguf'
  $repo = 'nvidia/nemotron-3.5-asr-streaming-0.6b'
  $revision = 'ea30d66debe3740a08b573244286791d423d6b3e'
  $dir = Join-Path $root 'streaming'
  Invoke-Checked uv @(
    'tool', 'run', '--from', 'huggingface_hub', 'hf', 'download', $repo, $name,
    '--revision', $revision, '--local-dir', $dir
  )
  if ((Get-FileHash -LiteralPath (Join-Path $dir $name)).Hash -ine '3fc991d3badad7277c11030a7519832cddaf2057aafed6d4b25147e953a070b1') {
    throw 'Streaming model checksum mismatch'
  }
}

if ($decoders.Count -gt 0 -or $Models -contains 'Streaming') {
  $runtime = 'nemo-speech-0.3.1-windows-x86_64-cuda'
  $runtimeExe = Join-Path $root "$runtime/bin/nemo-speech.exe"
  if (!(Test-Path -LiteralPath $runtimeExe -PathType Leaf)) {
    $archive = Join-Path $root "$runtime.zip"
    $url = "https://github.com/NVIDIA/NeMo-Speech.cpp/releases/download/v0.3.1/$runtime.zip"
    $sha256 = 'bb10ec6dc4bbc0b385a3a8c104ec85e64453a66b55ed1b7634fb978ea3844279'
    if (!(Test-Path -LiteralPath $archive -PathType Leaf) -or (Get-FileHash -LiteralPath $archive).Hash -ine $sha256) {
      Invoke-Checked curl.exe @('--fail', '--location', '--retry', '3', '--continue-at', '-',
        '--output', $archive, $url)
    }
    if ((Get-FileHash -LiteralPath $archive).Hash -ine $sha256) { throw 'NeMo archive checksum mismatch' }
    Invoke-Checked tar.exe @('-xf', $archive, '-C', $root)
    if (!(Test-Path -LiteralPath $runtimeExe -PathType Leaf)) { throw "NeMo runtime missing after extraction: $runtimeExe" }
  }
  Invoke-Checked $runtimeExe @('--version')
}

Write-Output "Model Lab assets: $root"
