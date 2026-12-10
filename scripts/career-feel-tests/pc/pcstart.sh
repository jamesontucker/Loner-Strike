#!/bin/bash
# pcstart.sh <local ps1>: start it in the user's desktop session, don't wait
scp -q "$1" jameson_pc:F:/ls-feelp/cmd.ps1
ssh jameson_pc 'del F:\ls-feelp\job.done 2>nul & schtasks /create /tn ls-feelc /tr "wscript.exe F:\ls-feelp\run.vbs" /sc once /st 23:59 /it /f >nul & schtasks /run /tn ls-feelc'
