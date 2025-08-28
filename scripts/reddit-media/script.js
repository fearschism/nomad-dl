// Reddit Media Scraper Script
// Downloads images and videos from Reddit posts

function main(url, options = {}) {
    const mediaTypes = options.mediaTypes || 'both';
    const maxItems = Math.min(options.maxItems || 50, 200);
    
    // Parse Reddit URL
    const redditMatch = url.match(/reddit\.com\/r\/([^\/]+)/);
    const subreddit = redditMatch ? redditMatch[1] : 'popular';
    
    // Simulate Reddit API response
    const posts = [
        {
            id: 'abc123',
            title: 'Amazing sunset photo',
            url: 'https://i.redd.it/sunset_photo.jpg',
            media_type: 'image',
            author: 'photographer123',
            subreddit: subreddit
        },
        {
            id: 'def456',
            title: 'Funny cat video',
            url: 'https://v.redd.it/cat_video.mp4',
            media_type: 'video',
            author: 'catLover',
            subreddit: subreddit
        },
        {
            id: 'ghi789',
            title: 'Beautiful landscape',
            url: 'https://i.imgur.com/landscape.png',
            media_type: 'image',
            author: 'natureLover',
            subreddit: subreddit
        }
    ];
    
    const downloads = [];
    let processedCount = 0;
    
    for (const post of posts) {
        if (processedCount >= maxItems) break;
        
        // Filter by media type
        if (mediaTypes === 'images' && post.media_type !== 'image') continue;
        if (mediaTypes === 'videos' && post.media_type !== 'video') continue;
        
        const extension = post.url.split('.').pop();
        const filename = `${post.subreddit}_${post.id}_${post.title.replace(/[^a-zA-Z0-9]/g, '_').substring(0, 50)}.${extension}`;
        
        downloads.push({
            url: post.url,
            filename: filename,
            title: post.title,
            metadata: {
                subreddit: post.subreddit,
                author: post.author,
                post_id: post.id,
                media_type: post.media_type
            }
        });
        
        processedCount++;
    }
    
    downloads.forEach(download => {
        emit('download', download);
    });
    
    return {
        success: true,
        message: `Found ${downloads.length} media items from r/${subreddit}`
    };
}
