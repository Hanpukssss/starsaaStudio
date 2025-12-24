<?php

namespace App\Http\Requests;

use Illuminate\Foundation\Http\FormRequest;

class StoreSessionRequest extends FormRequest
{
    public function authorize(): bool
    {
        return true;
    }

    public function rules(): array
    {
        return [
            'photo_package_id' => ['required', 'exists:photo_packages,id'],
            'session_date' => ['required', 'date'],
            'start_time' => ['required', 'date_format:H:i'],
            'max_slots' => ['required', 'integer', 'min:1'],
            'status' => ['sometimes', 'string'],
        ];
    }
}
