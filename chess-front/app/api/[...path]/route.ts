// app/api/[...path]/route.ts
import { NextRequest, NextResponse } from 'next/server';

const BACKEND = process.env.BACK_API_URL!; // внутренний адрес бэка

async function proxy(
  req: NextRequest,
  { params }: { params: Promise<{ path: string[] }> },
) {
  const { path } = await params;
  const url = `${BACKEND}/${path.join('/')}${req.nextUrl.search}`;

  const headers = new Headers(req.headers); // тут едет и Cookie
  headers.delete('host');
  headers.set('x-forwarded-host', req.headers.get('host') ?? '');
  headers.set('x-forwarded-proto', req.nextUrl.protocol.replace(':', ''));

  const res = await fetch(url, {
    method: req.method,
    headers,
    body: ['GET', 'HEAD'].includes(req.method)
      ? undefined
      : await req.arrayBuffer(),
    redirect: 'manual', // важно: не следовать за 302 от callback
  });

  const out = new Headers();
  res.headers.forEach((v, k) => {
    const key = k.toLowerCase();
    if (['set-cookie', 'content-encoding', 'content-length', 'transfer-encoding'].includes(key)) return;
    out.append(k, v);
  });
  // несколько Set-Cookie нужно добавлять по одному
  for (const c of res.headers.getSetCookie()) out.append('set-cookie', c);

  return new NextResponse(res.body, { status: res.status, headers: out });
}

export { proxy as GET, proxy as POST, proxy as PUT, proxy as PATCH, proxy as DELETE };
