CREATE TYPE video_status AS ENUM ('pending', 'running', 'completed', 'failed');

CREATE TABLE products (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    source TEXT NOT NULL,
    source_url TEXT NOT NULL,
    title TEXT NOT NULL,
    price BIGINT,
    currency TEXT NOT NULL DEFAULT 'IDR',
    sold_count BIGINT,
    rating DOUBLE PRECISION,
    shop_name TEXT,
    image_url TEXT,
    description TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (tenant_id, source_url)
);

CREATE TABLE product_snapshots (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    product_id UUID NOT NULL REFERENCES products(id) ON DELETE CASCADE,
    price BIGINT,
    sold_count BIGINT,
    captured_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE ads (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    source TEXT NOT NULL,
    source_url TEXT NOT NULL,
    title TEXT NOT NULL,
    brand TEXT,
    body TEXT,
    landing_url TEXT,
    video_url TEXT,
    industry TEXT,
    objective TEXT,
    like_count BIGINT,
    click_rate DOUBLE PRECISION,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (tenant_id, source_url)
);

CREATE TABLE techniques (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    ad_id UUID NOT NULL REFERENCES ads(id) ON DELETE CASCADE,
    hook TEXT NOT NULL,
    offer TEXT NOT NULL,
    call_to_action TEXT NOT NULL,
    format TEXT NOT NULL,
    emotion TEXT NOT NULL,
    summary TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE videos (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    product_id UUID NOT NULL REFERENCES products(id) ON DELETE CASCADE,
    technique_id UUID NOT NULL REFERENCES techniques(id) ON DELETE CASCADE,
    status video_status NOT NULL DEFAULT 'pending',
    scene TEXT,
    narration TEXT,
    caption TEXT,
    render_task_id TEXT,
    file_name TEXT,
    error TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_snapshots_product ON product_snapshots(product_id, captured_at);
CREATE INDEX idx_techniques_tenant ON techniques(tenant_id, created_at);
CREATE INDEX idx_videos_tenant ON videos(tenant_id, created_at);
CREATE INDEX idx_videos_open ON videos(status, updated_at) WHERE status IN ('pending', 'running');
