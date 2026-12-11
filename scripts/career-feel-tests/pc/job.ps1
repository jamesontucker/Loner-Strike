$d='F:\ls-feelp'
Remove-Item "$d\job.done" -EA SilentlyContinue
try { & "$d\cmd.ps1" *> "$d\job.out" } catch { $_ | Out-File "$d\job.out" -Append }
'ok' | Out-File "$d\job.done"
