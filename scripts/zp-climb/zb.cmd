@echo off
rem zb.cmd <out.dll> : build the zpclimb brain from zc.bundle (branch ls-120zpclimb) in a build slot (F:\ls-buildslots\RULES.txt),
rem MSBuild below normal, CL_MPCount 2; then copy rg\msvc\Release\mp.dll to <out.dll> yourself if the copy below misses it
set R=S:\ls-agents\zpclimb
set TMP=%R%\tmp
set TEMP=%R%\tmp
mkdir %TMP% 2>nul
cd /d %R%
set SLOT=
mkdir F:\ls-buildslots\slot1 2>nul && set SLOT=slot1
if "%SLOT%"=="" mkdir F:\ls-buildslots\slot2 2>nul && set SLOT=slot2
if "%SLOT%"=="" (echo NO SLOT & exit /b 3)
echo zpclimb brain build > F:\ls-buildslots\%SLOT%\owner.txt
echo start %time% %SLOT% > zb.log
if not exist rg git clone -q F:\ls-dev\rg120n3 rg >> zb.log 2>&1
cd rg
git fetch -q -f ..\zc.bundle ls-120zpclimb >> ..\zb.log 2>&1
git checkout -q -f --detach FETCH_HEAD >> ..\zb.log 2>&1
git log --oneline -1 >> ..\zb.log
cd ..
start /b /belownormal /wait "" "C:\Program Files\Microsoft Visual Studio\2022\Community\MSBuild\Current\Bin\amd64\MSBuild.exe" rg\msvc\ReGameDLL.sln -p:Configuration=Release /t:Build /p:Platform=Win32 /p:PlatformToolset=v143 /p:XPDeprecationWarning=false /v:minimal /m:1 /nodeReuse:false /p:CL_MPCount=2 > rg.log 2>&1
set RC=%ERRORLEVEL%
echo RG %RC% %time% >> zb.log
if "%RC%"=="0" copy /y rg\msvc\Release\mp.dll %1 >> zb.log 2>&1
if "%RC%"=="0" copy /y rg\msvc\Release\mp.pdb %~dpn1.pdb >> zb.log 2>&1
rmdir /s /q F:\ls-buildslots\%SLOT%
type zb.log
findstr /i " error " rg.log
