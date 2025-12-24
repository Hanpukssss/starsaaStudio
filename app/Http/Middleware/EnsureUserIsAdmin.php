<?php

namespace App\Http\Middleware;

use Closure;
use Illuminate\Http\Request;

class EnsureUserIsAdmin
{
    public function handle(Request $request, Closure $next)
    {
        if (! $request->user('api') || ! $request->user('api')->isAdmin()) {
            abort(403, 'Admin only');
        }

        return $next($request);
    }
}
