$ErrorActionPreference='Stop'
$projectRoot=Split-Path -Parent $PSScriptRoot
$pythonPath=Join-Path $env:LOCALAPPDATA 'Programs\Python\Python314\python.exe'
if(-not(Test-Path -LiteralPath $pythonPath)){throw 'Python3.14 required; set pythonPath for this machine'}
& $pythonPath (Join-Path $PSScriptRoot 'build_native.py')
if($LASTEXITCODE){throw 'Rust build failed'}
& $pythonPath (Join-Path $PSScriptRoot 'build_supervisor.py')
if($LASTEXITCODE){throw 'Supervisor build failed'}
