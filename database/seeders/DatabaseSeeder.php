<?php

namespace Database\Seeders;

use App\Models\Booking;
use App\Models\PhotoPackage;
use App\Models\StudioSession;
use App\Models\User;
use Illuminate\Database\Seeder;
use Illuminate\Support\Facades\Hash;
use Illuminate\Support\Str;

class DatabaseSeeder extends Seeder
{
    /**
     * Seed the application's database.
     */
    public function run(): void
    {
        $admin = User::updateOrCreate(
            ['email' => 'admin@gmail.com'],
            [
                'name' => 'Admin Studio',
                'password' => Hash::make('admin123'),
                'role' => 'admin',
            ]
        );

        $customer = User::updateOrCreate(
            ['email' => 'customer@starsaa.test'],
            [
                'name' => 'Customer Demo',
                'password' => Hash::make('password'),
                'role' => 'customer',
            ]
        );

        $packages = PhotoPackage::query()->insertOrIgnore([
            [
                'uuid' => (string) Str::uuid(),
                'slug' => 'portrait-basic',
                'name' => 'Portrait Basic',
                'price' => 500000,
                'duration_minutes' => 60,
                'description' => 'Sesi potret pribadi dengan 10 hasil edit.',
                'image_url' => 'https://images.unsplash.com/photo-1524504388940-b1c1722653e1?auto=format&fit=crop&w=900&q=80',
                'is_active' => true,
                'created_at' => now(),
                'updated_at' => now(),
            ],
            [
                'uuid' => (string) Str::uuid(),
                'slug' => 'family-deluxe',
                'name' => 'Family Deluxe',
                'price' => 850000,
                'duration_minutes' => 90,
                'description' => 'Sesi keluarga hingga 6 orang, 15 hasil edit.',
                'image_url' => 'https://images.unsplash.com/photo-1520854221050-0f4caff449fb?auto=format&fit=crop&w=900&q=80',
                'is_active' => true,
                'created_at' => now(),
                'updated_at' => now(),
            ],
        ]);

        $basic = PhotoPackage::where('slug', 'portrait-basic')->first();
        $deluxe = PhotoPackage::where('slug', 'family-deluxe')->first();

        $session = StudioSession::create([
            'photo_package_id' => $basic?->id,
            'session_date' => now()->addDay()->toDateString(),
            'start_time' => '10:00',
            'max_slots' => 3,
            'remaining_slots' => 3,
            'status' => 'scheduled',
        ]);

        Booking::create([
            'user_id' => $customer->id,
            'studio_session_id' => $session->id,
            'total_price' => $basic?->price ?? 500000,
            'status' => 'confirmed',
            'notes' => 'Sample booking',
        ]);
    }
}
