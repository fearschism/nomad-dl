// GitHub Releases Downloader Script
// Downloads release assets from GitHub repositories

function main(url, options = {}) {
    const repoMatch = url.match(/github\.com\/([^\/]+)\/([^\/]+)/);
    if (!repoMatch) {
        throw new Error('Invalid GitHub repository URL');
    }
    
    const [, owner, repo] = repoMatch;
    const includePreReleases = options.includePreReleases || false;
    const assetFilter = new RegExp(options.assetFilter || '.*');
    
    // Simulate API call to GitHub releases
    const releases = [
        {
            tag_name: 'v1.2.0',
            name: 'Release 1.2.0',
            prerelease: false,
            assets: [
                { name: 'app-windows.exe', browser_download_url: `https://github.com/${owner}/${repo}/releases/download/v1.2.0/app-windows.exe` },
                { name: 'app-linux.tar.gz', browser_download_url: `https://github.com/${owner}/${repo}/releases/download/v1.2.0/app-linux.tar.gz` }
            ]
        },
        {
            tag_name: 'v1.2.0-beta',
            name: 'Release 1.2.0 Beta',
            prerelease: true,
            assets: [
                { name: 'app-windows-beta.exe', browser_download_url: `https://github.com/${owner}/${repo}/releases/download/v1.2.0-beta/app-windows-beta.exe` }
            ]
        }
    ];
    
    const filteredReleases = releases.filter(release => includePreReleases || !release.prerelease);
    
    const downloads = [];
    filteredReleases.forEach(release => {
        release.assets.forEach(asset => {
            if (assetFilter.test(asset.name)) {
                downloads.push({
                    url: asset.browser_download_url,
                    filename: asset.name,
                    title: `${release.name} - ${asset.name}`,
                    metadata: {
                        repository: `${owner}/${repo}`,
                        release: release.tag_name,
                        prerelease: release.prerelease
                    }
                });
            }
        });
    });
    
    downloads.forEach(download => {
        emit('download', download);
    });
    
    return {
        success: true,
        message: `Found ${downloads.length} release assets for ${owner}/${repo}`
    };
}
