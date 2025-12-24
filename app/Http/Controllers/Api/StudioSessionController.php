<?php

namespace App\Http\Controllers\Api;

use App\Http\Controllers\Controller;
use App\Http\Requests\StoreSessionRequest;
use App\Models\StudioSession;
use Illuminate\Http\Request;

class StudioSessionController extends Controller
{
    public function index()
    {
        $sessions = StudioSession::with('package')
            ->orderBy('session_date')
            ->orderBy('start_time')
            ->get();

        return response()->json($sessions);
    }

    public function show(StudioSession $session)
    {
        $session->load('package');
        return response()->json($session);
    }

    public function store(StoreSessionRequest $request)
    {
        $data = $request->validated();
        $data['remaining_slots'] = $data['max_slots'];

        $session = StudioSession::create($data);

        return response()->json($session, 201);
    }

    public function update(StoreSessionRequest $request, StudioSession $session)
    {
        $data = $request->validated();

        if (isset($data['max_slots'])) {
            $difference = $data['max_slots'] - $session->max_slots;
            $data['remaining_slots'] = max(0, $session->remaining_slots + $difference);
        }

        $session->update($data);

        return response()->json($session->fresh());
    }

    public function destroy(StudioSession $session)
    {
        $session->delete();

        return response()->json(['message' => 'Session deleted']);
    }
}
