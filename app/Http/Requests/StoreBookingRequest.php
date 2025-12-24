<?php

namespace App\Http\Requests;

use Illuminate\Foundation\Http\FormRequest;

class StoreBookingRequest extends FormRequest
{
    public function authorize(): bool
    {
        return true;
    }

    public function rules(): array
    {
        return [
            'studio_session_id' => ['required', 'exists:studio_sessions,id'],
            'notes' => ['nullable', 'string'],
        ];
    }
}
