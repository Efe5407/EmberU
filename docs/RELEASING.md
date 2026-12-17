# Release checklist

- Review Git history, author addresses, tags and old branches for private information before changing repository visibility. A source snapshot omits history.
- Confirm the default branch contains the release code and documentation. Enable private vulnerability reporting and review Actions permissions.
- Check upstream updates, dependency notices, bundled fonts, compiled yt-dlp dependencies and corresponding FFmpeg build sources before distributing binaries.
- Run the Windows checks from a clean checkout. Test a fresh library and an upgrade with a disposable library.
- Run `./build.ps1 -Public -Live` with RETUBE_SOAK_SECONDS set to 120. Check playback after a seek, automatic recovery and normal end of playback.
- Run ./installer.ps1 and ./test-installer.ps1. Verify installed and portable builds on a clean Windows x64 system. Verify launch, both themes, scaling, audio output, shortcuts, settings persistence and the archive hash.
- Review the ZIP manifest, publish a versioned source archive and include checksums and known limitations with any portable release. State whether binaries are signed.
