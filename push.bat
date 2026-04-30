@echo off
setlocal enabledelayedexpansion

rem ============================================================
rem zMUD-NG one-click push to GitHub
rem Place this file in D:\Projects\zmud-ng and double-click.
rem ============================================================

cd /d "%~dp0"

echo.
echo ============================================================
echo  zMUD-NG GitHub Push
echo ============================================================
echo.

git rev-parse --git-dir >nul 2>&1
if errorlevel 1 (
    echo [ERROR] Not a git repo. Place push.bat in project root.
    pause
    exit /b 1
)

echo [Current changes]
git status --short
echo.

git diff --quiet HEAD --
set DIRTY=%errorlevel%
git diff --cached --quiet HEAD --
set CACHED=%errorlevel%

for /f %%i in ('git ls-files --others --exclude-standard ^| find /c /v ""') do set UNTRACKED=%%i

if %DIRTY%==0 if %CACHED%==0 if %UNTRACKED%==0 (
    echo [Info] Nothing to commit.
    echo.
    pause
    exit /b 0
)

echo.
set /p MSG="Commit message (Enter for default 'Update'): "
if "!MSG!"=="" set MSG=Update

echo.
echo [1/3] git add .
git add .
if errorlevel 1 (
    echo [ERROR] git add failed
    pause
    exit /b 1
)

echo.
echo [2/3] git commit
git commit -m "!MSG!"
if errorlevel 1 (
    echo [ERROR] git commit failed
    pause
    exit /b 1
)

echo.
echo [3/3] git push
git push
if errorlevel 1 (
    echo [ERROR] git push failed. Check network or GitHub auth.
    pause
    exit /b 1
)

echo.
echo ============================================================
echo  Push complete!
echo  https://github.com/qqoqto/zmud-ng
echo ============================================================
echo.
pause
endlocal
