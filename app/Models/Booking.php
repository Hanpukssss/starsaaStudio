<?php

namespace App\Models;

use Illuminate\Database\Eloquent\Factories\HasFactory;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Str;

class Booking extends Model
{
    use HasFactory;

    protected $fillable = [
        'uuid',
        'reference',
        'user_id',
        'studio_session_id',
        'total_price',
        'status',
        'notes',
    ];

    protected static function booted(): void
    {
        static::creating(function (Booking $booking) {
            $booking->uuid ??= (string) Str::uuid();
            $booking->reference ??= 'BK-' . Str::upper(Str::random(8));
        });
    }

    public function user()
    {
        return $this->belongsTo(User::class);
    }

    public function session()
    {
        return $this->belongsTo(StudioSession::class, 'studio_session_id');
    }
}
