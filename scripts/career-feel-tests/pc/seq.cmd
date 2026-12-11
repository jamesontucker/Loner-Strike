@echo off
rem seq.cmd a.json b.json ... : feelrun one after another (below normal), then seq.done
del F:\ls-feelp\seq.done 2>nul
:loop
if "%~1"=="" goto end
C:\Users\Jameson\AppData\Local\Programs\Python\Python310\python.exe -I -B F:\ls-feelp\feelrun.py F:\ls-feelp\%~1
shift
goto loop
:end
echo done> F:\ls-feelp\seq.done
