<?php

namespace App\Models;

use Illuminate\Database\Eloquent\Factories\HasFactory;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Str;

class PhotoPackage extends Model
{
    use HasFactory;

    protected $fillable = [
        'uuid',
        'slug',
        'name',
        'price',
        'duration_minutes',
        'description',
        'image_url',
        'is_active',
    ];

    protected static function booted(): void
    {
        static::creating(function (PhotoPackage $package) {
            $package->uuid ??= (string) Str::uuid();
            if (empty($package->slug)) {
                $base = Str::slug($package->name);
                $package->slug = $base ?: Str::random(8);
            }
        });
    }

    public function sessions()
    {
        return $this->hasMany(StudioSession::class);
    }
}
