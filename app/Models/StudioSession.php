<?php

namespace App\Models;

use Illuminate\Database\Eloquent\Factories\HasFactory;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Str;

class StudioSession extends Model
{
    use HasFactory;

    protected $fillable = [
        'uuid',
        'code',
        'photo_package_id',
        'session_date',
        'start_time',
        'max_slots',
        'remaining_slots',
        'status',
    ];

    protected $casts = [
        'session_date' => 'date',
        'start_time' => 'datetime:H:i',
    ];

    protected static function booted(): void
    {
        static::creating(function (StudioSession $session) {
            $session->uuid ??= (string) Str::uuid();
            $session->code ??= 'SS-' . Str::upper(Str::random(6));
            $session->remaining_slots = $session->remaining_slots ?: $session->max_slots;
        });
    }

    public function package()
    {
        return $this->belongsTo(PhotoPackage::class, 'photo_package_id');
    }

    public function bookings()
    {
        return $this->hasMany(Booking::class);
    }
}
