<?php

namespace App\Http\Controllers\Api;

use App\Http\Controllers\Controller;
use App\Http\Requests\StoreBookingRequest;
use App\Models\Booking;
use App\Models\StudioSession;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\DB;

class BookingController extends Controller
{
    public function index()
    {
        $query = Booking::with(['session.package', 'user'])->latest();

        if (! auth('api')->user()->isAdmin()) {
            $query->where('user_id', auth('api')->id());
        }

        return response()->json($query->get());
    }

    public function store(StoreBookingRequest $request)
    {
        $session = StudioSession::with('package')->findOrFail($request->input('studio_session_id'));

        if ($session->remaining_slots <= 0) {
            return response()->json(['message' => 'No available slots for this session'], 422);
        }

        $booking = DB::transaction(function () use ($session, $request) {
            $session->decrement('remaining_slots');

            return Booking::create([
                'user_id' => auth('api')->id(),
                'studio_session_id' => $session->id,
                'total_price' => $session->package->price,
                'status' => 'confirmed',
                'notes' => $request->input('notes'),
            ]);
        });

        return response()->json($booking->load('session.package'), 201);
    }

    public function updateStatus(Request $request, Booking $booking)
    {
        $this->authorizeAdmin();
        $request->validate(['status' => ['required', 'in:pending,confirmed,cancelled']]);

        $oldStatus = $booking->status;

        DB::transaction(function () use ($booking, $request, $oldStatus) {
            $booking->update(['status' => $request->input('status')]);

            if ($oldStatus !== 'cancelled' && $request->input('status') === 'cancelled') {
                $booking->session()->increment('remaining_slots');
            }
        });

        return response()->json($booking->fresh()->load('session.package'));
    }

    public function destroy(Booking $booking)
    {
        $this->authorizeAdmin();

        DB::transaction(function () use ($booking) {
            if ($booking->status !== 'cancelled') {
                $booking->session()->increment('remaining_slots');
            }
            $booking->delete();
        });

        return response()->json(['message' => 'Booking deleted']);
    }

    protected function authorizeAdmin(): void
    {
        if (! auth('api')->user()?->isAdmin()) {
            abort(403, 'Admin only');
        }
    }
}
