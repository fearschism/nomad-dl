// GitHub Profile Avatar Downloader Script
// Downloads profile avatars and organization logos

function main(url, options = {}) {
    const size = options.size || '240';
    const includeOrgs = options.includeOrgs !== false;
    
    // Parse GitHub URL to extract username or organization
    const profileMatch = url.match(/github\.com\/([^\/]+)(?:\/.*)?/);
    if (!profileMatch) {
        throw new Error('Invalid GitHub profile URL');
    }
    
    const username = profileMatch[1];
    
    // Simulate GitHub API response for user/org info
    const profiles = [
        {
            login: username,
            avatar_url: `https://avatars.githubusercontent.com/u/12345?v=4&s=${size}`,
            type: 'User',
            name: username.charAt(0).toUpperCase() + username.slice(1)
        }
    ];
    
    // Add some organization profiles if enabled
    if (includeOrgs) {
        profiles.push(
            {
                login: 'microsoft',
                avatar_url: `https://avatars.githubusercontent.com/u/6154722?v=4&s=${size}`,
                type: 'Organization',
                name: 'Microsoft'
            },
            {
                login: 'google',
                avatar_url: `https://avatars.githubusercontent.com/u/1342004?v=4&s=${size}`,
                type: 'Organization',
                name: 'Google'
            }
        );
    }
    
    const downloads = [];
    
    profiles.forEach(profile => {
        const filename = `${profile.login}_avatar_${size}px.png`;
        
        downloads.push({
            url: profile.avatar_url,
            filename: filename,
            title: `${profile.name || profile.login} (${profile.type}) Avatar`,
            metadata: {
                username: profile.login,
                type: profile.type,
                size: size,
                name: profile.name
            }
        });
    });
    
    downloads.forEach(download => {
        emit('download', download);
    });
    
    return {
        success: true,
        message: `Found ${downloads.length} avatar images (${size}px)`
    };
}
