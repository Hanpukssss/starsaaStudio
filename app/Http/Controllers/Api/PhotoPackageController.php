<?php

namespace App\Http\Controllers\Api;

use App\Http\Controllers\Controller;
use App\Http\Requests\StorePackageRequest;
use App\Models\PhotoPackage;
use Illuminate\Http\Request;
use Illuminate\Support\Str;

class PhotoPackageController extends Controller
{
    public function index()
    {
        $packages = PhotoPackage::query()
            ->when(auth('api')->check() && auth('api')->user()->isAdmin(), fn ($q) => $q, fn ($q) => $q->where('is_active', true))
            ->latest()
            ->get();

        return response()->json($packages);
    }

    public function show(string $slug)
    {
        $package = PhotoPackage::where('slug', $slug)->firstOrFail();

        return response()->json($package);
    }

    public function store(StorePackageRequest $request)
    {
        $data = $request->validated();
        $data['slug'] = Str::slug($data['name'] . '-' . Str::random(4));
        $data['is_active'] = array_key_exists('is_active', $data) ? $data['is_active'] : true;

        if ($request->hasFile('image')) {
            $data['image_url'] = $request->file('image')->store('packages', 'public');
        }

        $package = PhotoPackage::create($data);

        return response()->json($package, 201);
    }

    public function update(StorePackageRequest $request, PhotoPackage $package)
    {
        $data = $request->validated();
        if (isset($data['name'])) {
            $data['slug'] = Str::slug($data['name'] . '-' . Str::random(4));
        }
        if (! array_key_exists('is_active', $data)) {
            $data['is_active'] = true;
        }

        if ($request->hasFile('image')) {
            $data['image_url'] = $request->file('image')->store('packages', 'public');
        }

        $package->update($data);

        return response()->json($package);
    }

    public function destroy(PhotoPackage $package)
    {
        $package->delete();

        return response()->json(['message' => 'Package deleted']);
    }
}
